# Primer 06: Systems, Hardware, Concurrency & Rust Memory Model

> Mechanical sympathy from CPU pipelines and page tables up to atomics, `Pin`, `io_uring`, Miri, and deterministic simulation testing.

---

## 1. Hardware Performance Mental Model

Performance bugs are rarely big-O bugs — they are **memory-hierarchy, branch, and coherence** bugs.

### Latency Numbers Every Systems Engineer Internalizes

| Operation | Latency | Human Scale (`1 ns ≈ 1 s`) | Notes |
| :--- | :--- | :--- | :--- |
| L1 cache hit | ~1 ns (3–5 cyc) | 1 second | 32–64 KiB per core |
| Branch mispredict | ~5 ns (15–20 cyc) | 5 seconds | Pipeline flush & refetch |
| L2 cache hit | ~4 ns (~12 cyc) | 4 seconds | 256 KiB–1 MiB per core |
| L3 cache hit | ~15–20 ns | 18 seconds | Shared across cores |
| Main memory (DRAM) | ~60–100 ns | ~1.5 minutes | Bandwidth- & latency-bound |
| NVMe SSD random read | ~10–100 µs | 3–28 hours | PCIe queue depth matters |
| SATA SSD read | ~100–150 µs | ~1.5 days | Legacy queue bottleneck |
| Same-DC network RTT | ~50–500 µs | 14 hours–6 days | RPC serialization + NIC |
| Cross-continent RTT | ~40–150 ms | 1.3–4.7 years | Speed-of-light floor |

### Cache Lines, Locality & Layout (AoS vs SoA)

CPUs never fetch 1 byte — they fetch **64-byte cache lines** (128B on Apple Silicon M-series). Touching one field drags its neighbors along.

- **Spatial locality:** sequential array scans let the hardware prefetcher stream lines ahead of the loop.
- **Temporal locality:** keeping hot working sets inside L1/L2 avoids DRAM stalls.
- **AoS vs SoA:** If a loop updates only `pos.x` across 1M particles, **Array of Structs (AoS)** wastes cache bandwidth dragging `vel/color/hp` into L1; **Struct of Arrays (SoA)** packs consecutive `x` values tightly for both cache efficiency and SIMD loads.

```text
AoS (good for fetching 1 whole entity):   [x y vx vy | x y vx vy | x y vx vy]
SoA (good for batch loops & SIMD lanes):  [x x x x ...] [y y y y ...] [vx vx ...]
```

- **False Sharing:** Two threads writing to *different* variables that happen to sit on the **same 64-byte cache line** trigger MESI cache-coherence invalidations back and forth (10–50× slowdown). Fix: isolate per-thread hot counters with `#[repr(align(64))]` (or `crossbeam_utils::CachePadded`).

| MESI State | Meaning | Transition on Remote Write |
| :--- | :--- | :--- |
| **M** (Modified) | Only this core holds it; dirty vs DRAM | Flushes/transfers line, drops to **I** |
| **E** (Exclusive) | Only this core holds it; clean | Drops to **I** (no writeback) |
| **S** (Shared) | Multiple cores hold clean copies | All other cores drop to **I** |
| **I** (Invalid) | Stale / absent | Must fetch line from peer or DRAM |

```rust
use std::sync::atomic::AtomicU64;

#[repr(align(64))] // Forces each counter onto its own cache line (no ping-pong).
struct PaddedCounter(AtomicU64);
```

### Branches, ILP & SIMD

- **Branch misprediction:** Modern OoO cores speculate down one path. Unpredictable data-dependent branches (e.g., `if x > 0` on random input) flush the pipeline (~15–20 cycles). Prefer **branchless selection** (`cmov` / masks / arithmetic) when branches are near 50/50 predictable:
  ```rust
  // Compiler lowers this to conditional move (cmov / csel) on hot paths.
  let branchless_max = |a: i64, b: i64| if a > b { a } else { b };
  ```
- **ILP & loop-carried dependencies:** A single `sum += x` chains every iteration on the previous addition's latency. Unrolling into 4 independent accumulators breaks the dependency chain and fills parallel execution ports:
  ```rust
  let (mut s0, mut s1, mut s2, mut s3) = (0u64, 0, 0, 0);
  for chunk in data.chunks_exact(4) {
      s0 += chunk[0]; s1 += chunk[1]; s2 += chunk[2]; s3 += chunk[3];
  }
  let total = (s0 + s1) + (s2 + s3) + data.chunks_exact(4).remainder().iter().sum::<u64>();
  ```
- **SIMD lanes:** **NEON** (ARM, 128-bit = 4×`f32` / 16×`u8`), **AVX2** (x86-64, 256-bit = 8×`f32`), **AVX-512** (512-bit = 16×`f32`). Align hot buffers to lane width (16/32/64B) to avoid split cache-line penalties, and process scalar tail elements separately.

---

## 2. OS & Runtime Internals

### Virtual Memory, 4-Level Page Tables & TLB

Every memory dereference translates a virtual address (VA) to a physical frame. On x86-64 (48-bit VA, 4 KiB pages):

```text
Virtual Address (48-bit canonical):
[ PML4: 9b | PDPT: 9b | PD: 9b | PT: 9b | Offset: 12b ]
      │          │        │       │           │
      ▼          ▼        ▼       ▼           ▼
   CR3 -> L4 -> L3 -> L2 -> L1 -> Phys Frame + Offset
```

- **TLB (Translation Lookaside Buffer):** Caches recent VA→PA translations. A miss forces a hardware page-table walk (up to 4 DRAM hits unless cached). **Huge pages** (`2 MiB` / `1 GiB`) shrink page-table depth and dramatically cut TLB pressure for databases/JVMs. Multithreaded `munmap`/`mprotect` triggers expensive **TLB shootdowns** (IPIs to other cores).
- **Copy-on-Write (CoW) `fork`:** `fork()` duplicates only the page tables and marks shared pages read-only. Physical pages are copied lazily on the first write fault — fast startup, though Redis-style snapshot forks can spike memory under heavy write churn.
- **Syscalls & context switches:** A syscall crosses user→kernel privilege rings (saving registers, checking permissions, running kernel code, polluting branch predictors/caches; ~hundreds of ns to a few µs). Thread context switches add scheduler cost and cold-cache misses.

### I/O Models & Why `io_uring` Changes Rust Ownership

| Model | Mechanism | Syscalls / Op | Buffer Ownership Requirement |
| :--- | :--- | :--- | :--- |
| **Blocking** | Thread sleeps inside `read()`/`write()` | 1 | Stack/borrowed `&mut [u8]` works — stack frame stays alive until return |
| **Readiness** (`epoll`/`kqueue`) | Kernel says "fd is ready"; userspace calls non-blocking `read()` | ~1–2 | Borrowed `&mut [u8]` works — syscall executes synchronously during poll |
| **Completion** (`io_uring`) | Userspace writes SQE to shared ring; kernel performs I/O asynchronously and posts CQE | **Amortized ~0** (batched) | **Owned / `'static` pinned buffer required** until CQE arrives! |

```text
io_uring shared memory rings (mmap'd once, zero-copy between user & kernel):
  Userspace ──write SQE──> [ Submission Queue (SQ) ] ──consume──> Kernel
  Userspace <──read CQE──  [ Completion Queue (CQ) ] <──post──    Kernel
```

> **The Rust `io_uring` Safety Trap:** With readiness (`tokio` epoll), dropping a `Future` simply cancels interest — nothing writes into your buffer afterwards. With `io_uring`, the **kernel owns a raw pointer** to the buffer until the CQE is reaped. Dropping a future backed by a borrowed `&mut [u8]` while an SQE is in flight causes **kernel-induced use-after-free / silent memory corruption**.
> ```rust
> // Readiness (epoll):  async fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;
> // Completion (uring): async fn read<B: IoBufMut>(&self, buf: B) -> (io::Result<usize>, B);
> ```
> Ownership moves *into* the kernel for the duration of the I/O and comes back on completion.

---

## 3. Concurrency, Atomics & Reclamation

- **Data race (UB!):** Two+ threads access the same memory location concurrently, at least one is a write, and there is no synchronization. Rust prevents data races in safe code.
- **Race condition (logic bug):** Timing-dependent incorrect ordering (e.g., check-then-act across two separate `Mutex` locks). Safe Rust *does* allow race conditions!
- **`Send` / `Sync` auto-traits:**
  - `T: Send` — ownership may move across threads (`Rc<T>` is `!Send` because of non-atomic refcount).
  - `T: Sync` — `&T` may be shared across threads (`RefCell<T>` and `Cell<T>` are `Send` but `!Sync`).
  - `Mutex<T>: Sync` when `T: Send` (mutex serializes access, never handing out concurrent `&T`).
  - `RwLock<T>: Sync` when `T: Send + Sync` (multiple readers hold `&T` concurrently).
  - Raw pointers (`*const T`, `*mut T`) are `!Send + !Sync` by default; authors must prove soundness.

### Locks & Pitfalls

- **`RwLock`:** Can starve writers under continuous read traffic unless the implementation is writer-preferring (`parking_lot`).
- **`Condvar`:** Always wait inside a **`while !predicate` loop** to guard against spurious wakeups and stolen conditions.
- **Priority inversion:** High-priority thread blocks on a lock held by a low-priority thread preempted by a medium-priority CPU hog. Fixed by **priority inheritance** (e.g., `PTHREAD_PRIO_INHERIT`).

### Lock-Free CAS, ABA & Safe Reclamation

A lock-free update reads `old`, computes `new`, and retries `compare_exchange_weak(old, new, ...)` (`weak` can spuriously fail on LL/SC architectures like ARM, saving a loop instruction inside an outer retry loop).

```rust
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Lock-free monotonic max update via CAS loop.
fn fetch_max_relaxed(cell: &AtomicU64, cand: u64) -> u64 {
    let mut cur = cell.load(Relaxed);
    while cand > cur {
        match cell.compare_exchange_weak(cur, cand, Relaxed, Relaxed) {
            Ok(_) => return cur, // fetch_max returns the PREVIOUS value
            Err(actual) => cur = actual, // another thread won; retry with fresh value
        }
    }
    cur
}
```

```text
The ABA Problem on a Lock-Free Stack:
  T1 reads head = A (with A.next = B), gets preempted.
  T2 pops A, pops B, frees/reuses A, pushes A back (now A.next = C).
  T1 resumes: CAS(head, A -> B) SUCCEEDS because pointer bits match A!
  Result: head now points to FREED B -> instant corruption!
```

**Fixes:** (1) **Tagged pointers / 128-bit double-width CAS** `(ptr, version_tag)` incrementing on every pop; (2) **Safe memory reclamation** so nodes cannot be freed while another thread holds a snapshot pointer:

| Strategy | Core Mechanism | Memory Bound | Stall Sensitivity |
| :--- | :--- | :--- | :--- |
| **Epoch-Based (EBR)** (`crossbeam-epoch`) | Threads pin global epoch; retired garbage frees after 3 epoch advances | Unbounded if a thread stays pinned forever | One stalled pinned thread blocks ALL reclamation |
| **Hazard Pointers** | Each reader publishes exact protected pointers in thread-local slots; writers scan before freeing | Tightly bounded ($O(\text{threads} \times \text{hazards})$) | Immune to stalled threads, higher per-read fence overhead |

---

## 4. Memory Ordering & Happens-Before

Both the **compiler** and the **CPU** (store buffers, out-of-order loads) reorder memory operations unless constrained. Atomic orderings establish **happens-before** edges via synchronizes-with pairs:

| Ordering | Guarantees | Typical Use |
| :--- | :--- | :--- |
| `Relaxed` | Atomicity + single-variable modification order only | Telemetry counters, ID generators, stats |
| `Release` (store) | No prior read/write may move **after** this store | Publishing initialized data, lock unlock |
| `Acquire` (load) | No later read/write may move **before** this load | Reading published data, lock acquire |
| `AcqRel` (RMW) | Both `Acquire` and `Release` on a single read-modify-write | Reference count decrement, CAS state transitions |
| `SeqCst` | `AcqRel` + a single global total order agreed upon by **all** threads | Dekkers/Peterson-style mutual flags, rare coordination |

```rust
use std::sync::OnceLock;

// Safe one-time publish: OnceLock contains a proper atomic state machine
// (with the necessary Acquire/Release edges) inside the standard library.
struct Slot<T> {
    value: OnceLock<T>,
}

impl<T> Slot<T> {
    fn new() -> Self { Self { value: OnceLock::new() } }
    fn publish(&self, val: T) -> Result<(), T> { self.value.set(val) }
    fn get(&self) -> Option<&T> { self.value.get() }
}
```

A hand-rolled `AtomicBool` + `UnsafeCell<Option<T>>` version with safe `publish(&self)` / `take(&self)` methods is **unsound**: two threads can both observe `ready == false`, write the `UnsafeCell` concurrently, and race on the data and flag. If you need a custom one-shot or lock-free protocol, use an explicit atomic state machine (`EMPTY → WRITING → READY → TAKEN`) with `compare_exchange` and a documented drop story; otherwise prefer `OnceLock`, `LazyLock`, `Mutex`, or a channel.

**Why `SeqCst` is rarely free:** `Release`/`Acquire` on x86-64 compiles to plain `MOV` instructions (TSO already prevents load-load, store-store, load-store reordering). `SeqCst` *store* forces a **store-buffer drain** (`XCHG` or `MFENCE` — tens of cycles stalling the core) to prevent StoreLoad reordering. On ARM64/RISC-V (weak memory models), `SeqCst` adds stricter global ordering barriers (`LDAR`/`STLR` semantics and cross-thread visibility) that disable speculative memory overlap.

---

## 5. Async Rust Internals

Rust futures are **stackless, lazy state machines** — calling an `async fn` allocates zero heap memory and runs zero code until polled.

```text
async fn fetch(url: &str) -> Data {       enum FetchState<'a> {
    let conn = connect(url).await;   ==>      Start { url: &'a str },
    conn.read().await                         WaitConn { conn_fut: Connect<'a> },
}                                             WaitRead { read_fut: Read<'_> }, // <- borrows conn!
                                              Done,
                                          }
```

- **`Pin<P>` & self-referential borrows:** Notice `WaitRead` holds a reference into its own sibling field inside the same enum! If you moved that enum in memory after polling began, the internal pointer would dangle. `Pin<&mut Self>` guarantees the pointee stays at a fixed memory address until `Drop` (for `!Unpin` futures).
- **`Waker` vtable:** A `Waker` is a fat pair `(data: *const (), vtable: &'static RawWakerVTable)` with four fn pointers (`clone`, `wake`, `wake_by_ref`, `drop`), letting any executor embed its own refcounted task handle with zero generics.
- **Cooperative polling:** Executors run `poll()` on a small pool of worker threads. Blocking for 50 ms (sync file I/O, heavy CPU loop, `std::sync::Mutex` held across `.await`) starves every other task pinned to that worker. Use `spawn_blocking` or yield cooperatively.
- **`tokio::select!` cancellation safety:** When one branch finishes, losing branch futures are **dropped** at whatever `.await` they paused at.
  - *Cancel-safe:* `TcpListener::accept`, `mpsc::Receiver::recv`, `AsyncReadExt::read` (single read, partial bytes returned).
  - *NOT cancel-safe:* `AsyncReadExt::read_exact`, `AsyncWriteExt::write_all` (internal cursor/buffer lost on drop!), multi-step framed reads unless buffered externally.
- **Backpressure:** Unbounded channels trade latency spikes for OOM crashes. Always prefer bounded queues (`mpsc::channel(cap)`) so slow consumers propagate pushback upstream to producers.

---

## 6. Rust Safety, Soundness & Verification

- **Aliasing rules:** `&T` = shared, immutable (unless inside `UnsafeCell<T>`); `&mut T` = unique, exclusive access. LLVM emits `noalias` based on this; violating it (even without threads!) is instant UB under **Stacked Borrows / Tree Borrows**.
- **`UnsafeCell<T>`:** The *only* sound opt-out from shared-reference immutability. Casting `&T` to `*mut T` and writing without `UnsafeCell` is always UB.
- **`MaybeUninit<T>`:** Uninitialized bytes are invalid for primitives (and references/bools/enums). `MaybeUninit<T>` suppresses validity invariants until you write a valid value and call `unsafe { assume_init() }`. Avoid `mem::zeroed()`/`uninitialized()` for anything non-zeroable.

### Variance Cheatsheet

If `'long: 'short` (`'long` outlives `'short`), when is `F<'long>` a subtype of `F<'short>`?

| Type Constructor `F<T>` | Variance in `T` | Intuition |
| :--- | :--- | :--- |
| `&'a T`, `*const T`, `Box<T>`, `Vec<T>` | **Covariant** | Can shorten lifetime safely (read-only or uniquely owned) |
| `fn(T) -> U` | **Contravariant** in `T`, covariant in `U` | Function accepting `'short` can be replaced by one accepting `'long` |
| `&'a mut T`, `*mut T`, `Cell<T>`, `UnsafeCell<T>` | **Invariant** | Prevents writing a `'short` ref into a `&'long` slot (use-after-free!) |

### `// SAFETY:` Discipline & Verification Workflow

Every `unsafe` block needs a `// SAFETY:` comment proving each precondition from the callee's `# Safety` contract (pointer non-null, aligned, dereferenceable, initialized, aliasing-valid). Verify systematically:

| Tool | What It Proves / Catches | Limits |
| :--- | :--- | :--- |
| **Miri** (`cargo +nightly miri test`) | Interpreter catching UB: Stacked/Tree Borrows, uninit reads, alignment, leaks, data races | Dynamic (tests executed paths only); slow (~100–1000×) |
| **Loom** (`RUSTFLAGS="--cfg loom"`) | Exhaustively explores thread interleavings & weak memory reorderings (C11/Rust model) | State-space explosion — keep harnesses tiny (2–3 threads) |
| **Kani** (`cargo kani`) | Symbolic bounded model checker (CBMC): proves panic/UB/assertion freedom for **all** inputs up to bound | Loops need unwind bounds; struggles with huge heap graphs |

> **Practical workflow:** run **unit/proptests** on every save $\to$ **Miri** on `unsafe` modules in CI $\to$ **Loom** on custom atomics/locks $\to$ **Kani** on parsers, bit-twiddling, and math invariants.

---

## 7. Sans-I/O & Deterministic Simulation Testing (DST)

Distributed bugs (split-brain, dropped retries, clock skew, half-written WAL) happen once in 10,000 runs under real sockets. **Sans-I/O** separates *protocol logic* from *side effects*:

```text
                    ┌──────────────────────────────┐
  Event::Packet ───>│  Pure State Machine          │───> Action::Send(to, bytes)
  Event::Tick   ───>│  step(&mut self, ev)         │───> Action::SetTimer(at)
  Event::Fsync  ───>│  (NO sockets, NO clocks!)    │───> Action::WriteDisk(off, buf)
                    └──────────────────────────────┘
                       │                         │
          Production runtime              Simulation harness
          (epoll / io_uring / UDP)        (seeded RNG, virtual clock,
                                           drop/reorder/partition/crash)
```

In a **Deterministic Simulation Harness** (FoundationDB, TigerBeetle style):
- All nodes run single-threaded inside one process driven by a priority queue of virtual timestamps.
- A single `u64` seed drives RNG, UUIDs, network latency/drops/partitions, bit flips, and simulated power loss during `fsync`.
- **Every failure is 100% reproducible** from its seed alone — replay it under a debugger, shrink the trace, and turn a million-hour production fleet outage into a 200 ms unit test.

```rust
enum Event { Tick(u64), Recv { from: u32, payload: Vec<u8> }, DiskDone(u64) }
enum Action { Send { to: u32, payload: Vec<u8> }, SetTimer(u64), Fsync(u64, Vec<u8>) }

impl Node {
    /// Pure protocol core: same initial state + event sequence == identical output forever.
    fn step(&mut self, ev: Event, out: &mut Vec<Action>) {
        match ev {
            Event::Tick(now) => { /* schedule elections / retries using `now`, never Instant::now() */ }
            Event::Recv { from, payload } => { /* append entries, push Action::Fsync / Action::Send */ }
            Event::DiskDone(id) => { /* advance commit index only after durable write completes */ }
        }
        let _ = out;
    }
}
```
