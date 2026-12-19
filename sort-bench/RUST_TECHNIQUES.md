# Rust Techniques & Concepts Used in This Project

This is the Rust companion to [OPTIMIZATIONS.md](OPTIMIZATIONS.md) (the main course on CPU, hardware, and software optimization), [JOURNEY.md](JOURNEY.md) (the chronological optimization story), and [C_TECHNIQUES.md](C_TECHNIQUES.md) (the C-side companion). It teaches every Rust-specific concept used in this repository's two Rust implementations:

- `sort_parallel.rs` — optimized port of `sort_parallel.c` (~1,731 lines)
- `sort_parallel_simple.rs` — clean, readable rewrite (~418 lines)

Build command for both:

```bash
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o <binary> <source.rs>
```

---

## How to read this guide

This guide is organized as a progression: **how Rust differs from C → safe Rust patterns → unsafe Rust and FFI → concurrency and atomics → SIMD intrinsics → compiler/codegen craft → macros → review and exercises**. Each section states **what** the feature is, **where** it appears in the code, **why** it matters, **pitfalls**, and a **checkpoint**.

- Icons: 💡 key idea · ⚠️ trap · ✅ checkpoint · 🧪 exercise.
- Companion docs:
  - [README.md](README.md) — quickstart, repo map, syllabus
  - [JOURNEY.md](JOURNEY.md) — the chronological story behind these Rust ports (including the Chapter 13 compiler-codegen walls)
  - [OPTIMIZATIONS.md](OPTIMIZATIONS.md) — main course (pipelines, caches, SIMD theory, parallel algorithms, profiling, labs)
  - [C_TECHNIQUES.md](C_TECHNIQUES.md) — C equivalents and system interfaces

### Mental model: where Rust sits relative to C

```text
                   ┌─────────────────────────────────────┐
                   │           Safe Rust                 │
                   │  ownership, borrowck, slices, Vec,  │
                   │  threads::scope, iterators, Mutex   │
                   │  (compiler enforces memory safety)  │
                   └──────────────────┬──────────────────┘
                                      │ explicit `unsafe` boundary
                   ┌──────────────────▼──────────────────┐
                   │          Unsafe Rust                │
                   │  raw pointers, UnsafeCell,          │
                   │  static mut, intrinsics, FFI,       │
                   │  manual Sync/Send promises          │
                   │  (same low-level power as C)        │
                   └──────────────────┬──────────────────┘
                                      │
                              machine code / NEON
```

The **clean Rust** file stays mostly in the top box (with raw pointers only in the hot merge loop and NEON kernel). The **optimized Rust** file lives deliberately in the bottom box for its hot paths, recreating C's manual control while using Rust's type system for structure and safety where it doesn't cost performance.

### Table of contents

- [1. Build setup without Cargo](#1-build-setup-without-cargo)
- [2. Ownership, borrowing, and slices — safe Rust in practice](#2-ownership-borrowing-and-slices--safe-rust-in-practice)
- [3. Scoped threads and closures](#3-scoped-threads-and-closures)
- [4. Unsafe Rust: raw pointers, `UnsafeCell`, `static mut`, and `Sync`](#4-unsafe-rust-raw-pointers-unsafecell-static-mut-and-sync)
- [5. Atomics, memory ordering, and the persistent work pool](#5-atomics-memory-ordering-and-the-persistent-work-pool)
- [6. FFI and system interfaces (`extern "C"`)](#6-ffi-and-system-interfaces-extern-c)
- [7. NEON intrinsics in Rust](#7-neon-intrinsics-in-rust)
- [8. Macros and code-generation idioms](#8-macros-and-code-generation-idioms)
- [9. Compiler craft: attributes, inlining, alias checks, codegen](#9-compiler-craft-attributes-inlining-alias-checks-codegen)
- [10. Standard library and language inventory](#10-standard-library-and-language-inventory)
- [11. Correctness, testing, and a soundness audit checklist](#11-correctness-testing-and-a-soundness-audit-checklist)
- [12. The two Rust files compared](#12-the-two-rust-files-compared)
- [13. Exercises](#13-exercises)
- [14. Glossary of Rust-specific terms](#14-glossary-of-rust-specific-terms)
- [15. Further Rust reading](#15-further-rust-reading)

---

## 1. Build setup without Cargo

### What is used

- **Single-file crates compiled with `rustc` directly; no `Cargo.toml`, no external crates.** All functionality comes from `std`, `core`, and compiler-builtin NEON intrinsics (`std::arch::aarch64`).
- **`--edition 2021`**: language edition; uses edition-2021 rules (`unsafe fn` bodies require explicit `unsafe` blocks, `std::thread::scope` available).
- **`-C opt-level=3`**: LLVM O3-style optimization: loop vectorization, unrolling, SLP, inlining.
- **`-C target-cpu=native`**: enables host ISA features/scheduling (AArch64 NEON mandatory; native tuning; binary may not run on other CPUs).
- **`-C codegen-units=1`**: whole-crate LLVM view, improving cross-function inlining (default is often 16 units).
- **`-C panic=abort`**: panics abort instead of unwinding; smaller/faster code, no landing pads. Our hot paths avoid panics, and failures exit non-zero anyway.

### Why it matters

Rust's default debug build (overflow checks, bounds checks, 16 codegen units, unwinding, generic target) is not suitable for kernel benchmarking. These flags mirror C's `-O3 -march=native` performance posture. No unstable language features are needed despite a nightly compiler being installed.

### Pitfalls
- `target-cpu=native` is non-portable; use baseline AArch64 or runtime feature detection for distribution.
- `panic=abort` disables `catch_unwind` and destructors-on-panic.
- Without Cargo there is no profile abstraction; every `-C` flag must be specified manually.

✅ **Checkpoint:** What does `codegen-units=1` change, and why does `panic=abort` shrink code?

---

## 2. Ownership, borrowing, and slices — safe Rust in practice

The clean file `sort_parallel_simple.rs` is the best place to learn idiomatic safe Rust performance.

### What is used

- **`Vec<i32>` ownership**:
  - `let original = read_file(path);`
  - `let mut merge_copy = original.clone();`
  - `let mut bubble_copy = original.clone();`
  - `merge_copy == bubble_copy` uses `PartialEq` for slices/vecs.
- **Slices `&[i32]` / `&mut [i32]`**:
  - `insertion_sort(a: &mut [i32])`
  - `merge_into(left: &[i32], right: &[i32], out: &mut [i32])`
  - `a.windows(2).all(|w| w[0] <= w[1])` sorted check
  - `a.chunks_exact(4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()` file decoding
  - `a.chunks_mut(RUN)` split into mutable base runs
  - `dst[left..right].copy_from_slice(&src[left..right])`
- **`split_at_mut(take)`**: safe way to produce two disjoint `&mut [i32]` halves for threading:
  ```rust
  let (head, tail) = rest.split_at_mut(take);
  ```
- **Borrow-checker and ping-pong buffers**: you cannot hold `&a` and `&mut a` at once. The merge sort alternates reading from one buffer and writing to the other using a flag:
  ```rust
  let mut in_a = true;
  while width < n {
      if in_a { merge_level(&*a, &mut buf, width); }
      else    { merge_level(&buf, &mut *a, width); }
      in_a = !in_a;
      width *= 2;
  }
  if !in_a { a.copy_from_slice(&buf); }
  ```
  Each branch creates short-lived reborrows; ownership rules keep buffers valid. In the optimized file, raw pointers bypass this friction for the same ping-pong scheme.
- **`merge_all_runs(a: &mut [i32], mut bounds: Vec<usize>)`**: takes ownership of `bounds`, creates `next_bounds`, alternates calls with `&*/&mut` reborrows.
- **`merge_into` pointer fast path inside safe signatures**: converts slices via `as_ptr()`/`as_mut_ptr()` and uses raw pointer ops inside `unsafe`, but keeps loop bounds from `.len()`. Safety contract: `out.len() == left.len() + right.len()` and indices in range; callers satisfy it via slice construction.
- **`clamp`, `min`, `max`, `Option/Result`**:
  - `threads.clamp(1, 64)`
  - `(left + width).min(n)`
  - `std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)`
  - `std::fs::read` `match` with `eprintln!` + `std::process::exit(1)`

### Why it matters

Safe slices/iterators let the compiler prove bounds and optimize most loops; `split_at_mut` gives thread-safe disjoint chunks without `unsafe`; `copy_from_slice` maps to memcpy. The merge sort stays clean and correct while still running in ~13–16 ms at 1M (deliberately slower than the heavily SIMD optimized ~1 ms, but only ~1% of end-to-end benchmark time since bubble dominates).

### Pitfalls
- Trying to hold multiple mutable borrows of a slice (e.g., passing `&mut a[..mid]` and `&mut a[mid..]` while `a` is borrowed) requires `split_at_mut`, not index slicing.
- `copy_from_slice` panics on length mismatch.
- Never call `Vec::set_len` on uninitialized `i32` values to skip zeroing; reading uninitialized memory is UB even if C code "gets away with it". The optimized file uses FFI `malloc`/mmap for raw scratch; the clean file uses initialized `vec![i32::MAX; need]` and `vec![0i32; n]`.
- Safe indexing in the tightest scalar merge costs a little vs raw pointer indexing; if you need C-level speed, localize `unsafe` carefully (as `merge_into` does with pointers but still safe loop bounds).

✅ **Checkpoint:** Why does `split_at_mut` allow sending chunks to threads without `Arc<Mutex<_>>`? Why can't a simple `let mut s = &mut a;` loop split chunks by slicing?

---

## 3. Scoped threads and closures

### What is used

```rust
fn run_on_chunks<F: Fn(&mut [i32]) + Sync>(a: &mut [i32], t: usize, f: F) -> Vec<usize> {
    // build disjoint chunks via split_at_mut
    std::thread::scope(|scope| {
        for c in chunks {
            let f = &f;
            scope.spawn(move || f(c));
        }
    });
    bounds
}
```

- **`std::thread::scope`**: child threads borrow local data; guaranteed joined before scope returns. No `'static` bound, no `Arc`.
- **Trait bounds**:
  - `F: Fn(&mut [i32])` — callable through shared reference, no interior mutation of captures.
  - `+ Sync` — `&F` is `Send`, so the shared reference can be captured by each spawned thread.
  - `&mut [i32]` is `Send` because `i32: Send`.
- **`move` closure**: captures `c` (the disjoint mutable chunk) and the copied reference `f = &f` by value.
- **Threads in the optimized file** use `std::thread::Builder::new().spawn(move || pool_worker(id)).expect(...)`; `id: i32` is copied into the closure. Handles are stored as `JoinHandle<()>` in `Mutex<Vec<JoinHandle<()>>>`, and `pool_shutdown` drains/joins them.

### Why scoped threads in the simple file and a pool in the optimized file?

- Simple file: scoped threads make chunk sorting concise and safe; spawn/join per sort call is negligible relative to ~1 s bubble sort.
- Optimized file: merge levels run in ~1 ms total; creating/joining OS threads per level would dominate. Persistent workers wait on an atomic epoch, and scoped borrowing is impossible for threads that outlive a call — hence global static pool + atomics + raw pointers.

### Pitfalls
- `scope.spawn` requires closure `Send`; capturing non-`Send` types (like `Rc`) fails to compile.
- A panicking child propagates on scope exit; with `panic=abort` the process aborts.
- `Mutex::lock().unwrap()` panics only if poisoned (another thread panicked holding it); our cold-path usage is safe in practice.

✅ **Checkpoint:** Why doesn't the scoped closure need `'static`? What does `F: Sync` guarantee about `&f`?

---

## 4. Unsafe Rust: raw pointers, `UnsafeCell`, `static mut`, and `Sync`

The optimized file uses `unsafe` for C-level performance. Each unsafe capability is paired with a manual invariant.

### 4.1 Raw pointers and pointer arithmetic

```rust
#[inline(always)]
unsafe fn avec(base: *mut i32, v: usize, p: usize) -> *mut i32 {
    base.add((v * BP + p) * 4)
}
```

- Types `*mut i32`, `*const i32`, `*mut c_void`; null via `ptr::null()/null_mut()`.
- `.add(n)`, `.sub(n)`, `.offset(signed)`, `ptr::read`/`ptr::write`, `ptr::copy_nonoverlapping`.
- Casts: `t.src as *mut i32` (const→mut reinterpretation where ownership is known); alignment via `usize` casts:
  ```rust
  let base = (((mp as usize) + 63) & !63usize) as *mut i32;
  ```
- `idx` closure in `merge_seq_to` converts pointers to relative indices: `((p as usize) - (base as usize)) / size_of::<i32>()`. This bypasses provenance checks but stays within the same allocation; `offset_from` is the safer API.
- **Invariants:** in-bounds offsets, same allocation for pointer differences, non-overlap for `copy_nonoverlapping`, valid/initialized reads, no aliasing `&mut` alongside other live references. Kernel sizes include padding blocks (`V + BBK + 4`) and +16 ints alignment slack so lookahead/processing stays in-bounds.
- `unsafe fn` bodies require explicit `unsafe { ... }` blocks in edition 2021; this keeps all unsafe operations visible to grep/audit.

### 4.2 Const `transmute` for NEON masks

```rust
const NET_M_ALT: uint32x4_t =
    unsafe { std::mem::transmute::<[u32; 4], uint32x4_t>([0, 0xffff_ffff, 0, 0xffff_ffff]) };
```

- SIMD vector types are target-specific compiler types with fixed layout matching arrays of lanes; transmute in const context is evaluated at compile time.
- Compile-time length check prevents size mismatch.
- Target/endianness-specific; portable code would construct via intrinsics from arrays.

### 4.3 Global mutable state: `static mut` and `UnsafeCell`

- `static mut G_CPUS: [i32; 1024]`, `G_NCPUS`, `G_MERGE_SCRATCH`, `G_MERGE_SCRATCH_CAP` — accessed in `unsafe`, initialized/used in controlled phases (before threads for CPU list; main-only for merge scratch).
- `#![allow(static_mut_refs, dead_code)]` at crate root silences migration/dead-code lints.
- **`UnsafeCell`** is the language primitive permitting mutation through a shared reference. The work pool is structured as:

```rust
struct PoolShared { tasks: [PoolTask; MAX_POOL_TASKS], ntasks: i32, nworkers: i32,
                    chunk_a: *mut i32, chunk_scratch: *mut i32, chunk_out: *mut i32 }
struct Pool { shared: UnsafeCell<PoolShared>, epoch: AtomicI32, next_task: AtomicI32,
              completed: AtomicI32, stop: AtomicI32, ready: AtomicI32 }
struct PoolWrap(UnsafeCell<Pool>);
unsafe impl Sync for PoolWrap {}
static G_POOL: PoolWrap = PoolWrap(UnsafeCell::new(Pool { ... }));
```

- `PoolWrap` needs `unsafe impl Sync` because `UnsafeCell` is `!Sync` and raw pointers are neither `Send` nor `Sync`. The promise: access to `PoolShared` is synchronized by the epoch protocol (§5), not by the type system.
- `PoolTask` derives `Copy, Clone`; raw pointers are `Copy`, so tasks can be copied out and const-initialized (`NULL_TASK`).

### Why `UnsafeCell` is necessary

A `static` in Rust must be `Sync` (shared across threads). Without interior mutability, you cannot have worker threads read task data written by main. `UnsafeCell` lets us keep task fields in a compact contiguous array (like C) while atomics handle publication/completion. All aliasing and ordering obligations are manual; see §11.

### Pitfalls
- `static mut` references can alias; keep access single-threaded or synchronized.
- `unsafe impl Sync` on the wrapper is only sound as long as main never mutates `PoolShared` while workers read it; the epoch barrier enforces that.
- Creating `&mut` from raw pointer while another live reference exists is UB even in `unsafe`; keep access scoped or use raw pointer reads/writes.

✅ **Checkpoint:** Why can't `Pool` be `Sync` automatically? What exact invariant makes `unsafe impl Sync for PoolWrap` sound?

---

## 5. Atomics, memory ordering, and the persistent work pool

### 5.1 Atomics used

- `std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering}`.
- `AtomicI32` fields: `epoch`, `next_task`, `completed`, `stop`, `ready`.
- `AtomicBool` `POOL_INITED`; `AtomicUsize` `G_M4_MIN_TOTAL` (replacing C `__thread`).
- Static initializers: `AtomicI32::new(0)`, `Mutex::new(Vec::new())` are const.
- Operations: `load`, `store`, `fetch_add`, `swap` with explicit orderings.
- `std::sync::Mutex` protects only the cold join-handle vector; not a hot path.

### 5.2 Pool lifecycle and thread creation

```rust
fn pool_ensure(nworkers: i32) {
    if POOL_INITED.load(Relaxed) && POOL_NWORKERS.load(Relaxed) == nworkers { return; }
    pool_shutdown();
    // reset pool atomics/shared fields
    POOL_INITED.store(true, Relaxed);
    let mut handles = POOL_HANDLES.lock().unwrap();
    for i in 0..nworkers {
        let id = i + 1;
        let h = std::thread::Builder::new()
            .spawn(move || pool_worker(id))
            .expect("pthread_create failed");
        handles.push(h);
    }
    while pool.ready.load(Acquire) < nworkers { spin_yield(); }
}
```

Worker:
```rust
fn pool_worker(id: i32) {
    unsafe {
        set_self_affinity_slot(id);
        let pool = global_pool();
        pool.ready.fetch_add(1, Release);
        let mut my_epoch = 0;
        loop {
            let e;
            loop {
                let cur = pool.epoch.load(Acquire);
                if cur != my_epoch { e = cur; break; }
                if pool.stop.load(Acquire) != 0 { return; }
                spin_yield();
            }
            my_epoch = e;
            if pool.stop.load(Acquire) != 0 { return; }
            pool_drain(pool);
            pool.completed.fetch_add(1, Release);
        }
    }
}
```

### 5.3 Submission protocol and memory ordering

```rust
unsafe fn pool_submit(pool: &Pool, ntasks: i32) {
    let sh = &mut *pool.shared.get();
    sh.ntasks = ntasks;                              // write tasks & fields first
    pool.next_task.store(0, Relaxed);
    pool.completed.store(0, Relaxed);
    pool.epoch.fetch_add(1, Release);                // publish to workers
    pool_drain(pool);                                 // main participates
    pool.completed.fetch_add(1, Release);
    let participants = sh.nworkers + 1;
    while pool.completed.load(Acquire) < participants { spin_yield(); }
}
```

- **Release on epoch** makes all prior task/field writes visible to any worker that loads the new epoch with **Acquire**.
- **Relaxed `next_task.fetch_add(1)`** only hands out unique indices; task contents are already published, and the atomic operation's uniqueness doesn't need ordering with other memory.
- **Release `completed.fetch_add(1)`** + **Acquire check** create happens-before from all workers' task completions to main's next batch writes/overwrites.
- **`stop` + epoch bump** in `pool_shutdown` wakes parked workers so they can see `stop` and exit; `JoinHandle::join` waits for termination.
- **`spin_yield`** uses inline asm:
  ```rust
  fn spin_yield() { unsafe { core::arch::asm!("yield"); } }
  ```
  Equivalent to C's `__asm__ volatile("yield" ::: "memory")`; default `asm!` acts as a compiler barrier and emits the ARM yield hint.
- **Epoch barrier history:** an earlier pool reset task counters without an epoch participant barrier. A slow worker could fetch a stale index after main reset the queue, causing duplicate/premature task completion and rare mismatched outputs. The epoch/participants design fixes this; stress tests and ThreadSanitizer validated it.

### Why not `thread_local!` for the merge threshold?

The Rust port initially used:
```rust
thread_local! { static G_M4_MIN_TOTAL: Cell<usize> = const { Cell::new(128) }; }
```
C's `static __thread` is a fast local-exec TLS access. Rust's `thread_local!` can involve more machinery; since the merge threshold only selects 64 vs 128 and races on it are benign, it was replaced with `static G_M4_MIN_TOTAL: AtomicUsize` accessed with `Ordering::Relaxed` (single instruction load/store on ARM64).

### Pitfalls
- `Ordering::Relaxed` everywhere breaks the publication protocol: workers could see stale task fields.
- Spinning without a yield/compiler barrier can burn cycles or let compiler hoist loads.
- Holding `&mut *pool.shared.get()` while workers might run is aliasing UB; main must only mutate while workers are parked in epoch wait, before the Release that wakes them.
- Don't use a plain `Cell`/non-atomic across threads; Rust forbids it for types lacking `Sync`.

✅ **Checkpoint:** Explain which happens-before edges the pool relies on. What race would occur if `epoch` were stored with `Relaxed`? Why is `next_task` relaxed safe?

---

## 6. FFI and system interfaces (`extern "C"`)

Rust's standard library doesn't expose CPU affinity, raw `mmap`, or glibc `mallopt`; the optimized file declares C functions directly.

```rust
extern "C" {
    fn sched_getaffinity(pid: i32, cpusetsize: usize, mask: *mut u8) -> i32;
    fn pthread_self() -> usize;
    fn pthread_setaffinity_np(thread: usize, cpusetsize: usize, cpuset: *const u8) -> i32;
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn mallopt(param: i32, value: i32) -> i32;
}
```

- **`c_void`** from `std::ffi` for `void*`.
- **`cpu_set_t` replacement**: `[u64; 16]` (1024 bits = glibc `CPU_SETSIZE`) with bit ops; call `sched_getaffinity(0, 128, set.as_mut_ptr() as *mut u8)`; set bit for chosen CPU; `pthread_setaffinity_np(pthread_self(), 128, set.as_ptr() as *const u8)`. `pthread_t` mapped to `usize` (glibc AArch64 = unsigned long). These are ABI/glibc-specific assumptions; portable code should use the `libc` crate.
- **`mmap` constants**: `PROT_READ=1`, `PROT_WRITE=2`, `MAP_PRIVATE=0x02`, `MAP_ANONYMOUS=0x20`; check `mp as usize == usize::MAX` (i.e., `MAP_FAILED == (void*)-1`). `offset` declared `i64` (`off_t` on 64-bit Linux). `munmap` must receive the original `mp`, not the 64B-aligned base.
- **Allocator**: `malloc`/`free` for scratch; `mallopt(-3, 128*1024)` sets glibc `M_MMAP_THRESHOLD` (param `-3` is glibc's constant). Do not deallocate FFI `malloc` memory with `Vec`/`drop`, or vice versa; each stays in its own domain.
- **Fallback CPU count**: `std::thread::available_parallelism().map(|x| x.get()).unwrap_or(1)` when affinity call fails.
- All FFI calls are inside `unsafe`; return values checked or intentionally `let _ = ...` for best-effort affinity. No Rust callbacks are passed to C, so unwinding across FFI is not a concern; `panic=abort` gives additional safety.
- **Clean variant** avoids FFI entirely (no pinning/mmap/mallopt); it uses `available_parallelism` and safe `Vec` allocations.

### Why it matters
Affinity pinning reduced timing variance on the shared VM; per-chunk `mmap` significantly improved the 5-thread bubble kernel by avoiding cache-set/bank conflicts from contiguous shared scratch (the same finding as C); `mallopt` kept large allocations page-aligned.

### Pitfalls
- Wrong FFI signature/types cause UB (e.g., `pthread_t` is not always `usize` across platforms).
- `mmap` flags/constants differ across OSes (not portable to macOS/Windows as written).
- `free(NULL)` is a no-op in C, used intentionally when scratch is null; don't pass Rust-allocated pointers to `free`.
- `std::process::exit` skips destructors; manually free/unmap/join before exiting if needed.

✅ **Checkpoint:** Why does `mmap` need the original pointer for `munmap`? Which parts of the FFI declarations would change on x86-64 Linux or macOS?

---

## 7. NEON intrinsics in Rust

### Types and APIs

- `std::arch::aarch64::*` provides `int32x4_t`, `uint32x4_t`, `uint64x2_t`, `uint8x16_t`, `uint8x16x2_t`, etc.
- Loads/stores: `vld1q_s32(*const i32)`, `vst1q_s32(*mut i32, int32x4_t)`.
- Arithmetic/compare: `vminq_s32`, `vmaxq_s32`, `vcgeq_s32` (→ mask), `vaddq_u32`, `vaddvq_s32` (horizontal sum).
- Permutes: `vrev64q_s32`, `vzip1q_s32/vzip2q_s32`, `vuzp1q_s32/vuzp2q_s32`, `vtrn1q_u64/vtrn2q_u64`, `vqtbl1q_u8/vqtbl2q_u8`.
- **Const generic immediate**: `vextq_s32::<1>(a, b)` (Rust syntax for `vextq_s32(a,b,1)` in C).
- Bitwise select: `vbslq_s32(mask: uint32x4_t, if_true, if_false)`.
- Reinterprets: `vreinterpretq_s32_u8`, `vreinterpretq_u8_s32`, `vreinterpretq_u64_s32`, `vreinterpretq_s32_u64`, `vreinterpretq_s32_u32`.
- **`uint8x16x2_t`** tuple struct for `vqtbl2q_u8`:
  ```rust
  let tv = uint8x16x2_t(vreinterpretq_u8_s32(mn), vreinterpretq_u8_s32(mx));
  *pa = vreinterpretq_s32_u8(vqtbl2q_u8(tv, BM4_IDX_LO));
  ```
- **Arrays of vectors**: NEON types are `Copy`; `[vmin; 8]`, `[[vmin; 8]; 2]`, `[vmin; 3]` work.
- All intrinsics are `unsafe` functions; calls live inside `unsafe` blocks.

### Constants and tables

```rust
const REV4_IDX: uint8x16_t = unsafe {
    std::mem::transmute::<[u8; 16], uint8x16_t>([12,13,14,15, 8,9,10,11, 4,5,6,7, 0,1,2,3])
};
```

Rust had no direct C-style `static const uint32x4_t` initializer syntax; const `transmute` from same-sized arrays works and evaluates at compile time. Table-driven permutations (`vqtbl1q_u8`) can replace multi-instruction shuffles: we used `REV4_IDX` for reversing 4 lanes and `BM4_IDX_LO/HI` for paired bitonic merge permutations.

### What porting taught

- C `vextq_s32(a,b,N)` → Rust `vextq_s32::<N>(a,b)`; `uint8x16x2_t` constructed positionally.
- `rev4_lanes`: C GCC combined `vrev64+vext` into one `tbl`, Rust emitted two instructions; explicit `vqtbl1q_u8` matched C (though the main merge gap turned out to be sort16 alias fallback).
- `vld1q_s32` allows unaligned addresses on AArch64; k/scratch alignment is for cache performance.
- `vextq_s32` immediate N must be constant; const generics enforce it at compile time.
- `vmin`/`vmax` are the core of branchless SIMD compare-exchange: 4 pairs per instruction over lanes.

### Pitfalls
- Wrong lane index/table order silently corrupts sorting; test small sizes and duplicates.
- Endianness assumptions in byte tables; this code is little-endian AArch64-specific.
- Not having a stable `#[repr(align)]`-style attribute for functions or `_Pragma unroll`; LLVM behavior differs from GCC.

✅ **Checkpoint:** When should you write a custom `vqtbl` table vs rely on `vext/rev/zip`? Why are Rust intrinsics `unsafe`?

---

## 8. Macros and code-generation idioms

### `macro_rules!` used in the optimized file

- **`do_step!`** inside `bubble_kernel_p8`:
  ```rust
  macro_rules! do_step {
      ($ev:ident, $hp:ident, $ld:expr, $st:expr, $do_store:expr) => {{ ... }};
  }
  ```
  Expands one 32-element block step for the two fused cycles. Special parameter `$do_store` is a literal bool; `if $do_store` constant-folds away in the two prologue calls (`do_step!(ev, hp, n, 0, false)`), while the main loop passes `true`.
- **Hygiene lesson:** Originally the macro referred directly to local `ev` and `hp`. Rust's macro hygiene resolves identifiers at definition site (and locals must be in scope there); since `ev`/`hp` are declared inside the loop after the macro definition, the compiler rejected it with "not accessible due to macro hygiene." Fix: pass `$ev:ident, $hp:ident` explicitly. (In contrast, `cs16!` can reference the local array `v` because `v` is declared before the macro definition in the same function scope.)
- **`merge_step!`** inside `merge_seq_to`: updates pointer variables `$pa`, `$pb`, `$kp` (declared `mut` by caller) with one 8-output vector merge step; invoked four times per loop for 4-way interleaving. Macro parameters are expressions; mutating them requires identifiers/lvalues.
- **`cmpxchg_v!`, `bitonic_merge32!`**: expand repeated vector min/max compare-exchanges over `v0..v7` / `l0..l7` locals.
- **`cs16!(x, y)`**: expands scalar compare-exchange over array elements with constant indices in `sort16_network_to`; 60 comparators.
- **`macro_rules!` hygiene and scoping details:**
  - Metavariables `$x:ident`, `$x:expr`; repetition not heavily used here.
  - Identifiers introduced inside macro body don't collide with caller identifiers; identifiers referenced from macro body resolve at definition site (hence `$ev` passing).
  - Macros allow arbitrary token manipulation (e.g., statements/mutations) with zero runtime abstraction, at cost of readability and diagnostics.

### Functions vs macros

The clean Rust file rewrote `do_step!` as a normal `#[inline(always)]` function `bubble_step(...)`, achieving the same per-chunk bubble performance (slightly faster in one measurement) and much better readability. Conclusion: macros are a codegen control/style choice here, not inherently faster; use functions when they optimize equally well.

✅ **Checkpoint:** Why did `do_step!` need `$ev`/`$hp` passed in, while `cs16!` could see `v`? When would you prefer an inline function over a macro?

---

## 9. Compiler craft: attributes, inlining, alias checks, codegen

### Attributes

| Attribute | Examples | Purpose |
|---|---|---|
| `#[inline(always)]` | `avec`, `copy_i32`, `spin_yield`, `pool_drain`, `pool_run_task`, `merge_range_seq`, `merge_path_find`, network helpers | Force inline tiny hot helpers |
| `#[inline(never)]` | `bubble_kernel_p8`, `merge_seq_2w`, `merge_seq_to`? (`merge_seq_to` was tuned), `merge64_vec`, `bitonic_merge64_inplace`, `sort16_blocks` / `sort16_blocks_inplace` | Prevent code bloat, match C outlining, isolate vectorization/alias analysis |
| `#[derive(Clone, Copy)]` | `PoolTask` | Cheap bit copies for const arrays/worker reads |
| `#[allow(static_mut_refs, dead_code)]` | crate root | Lint control for C-ported/global code |

### The in-place sort16 alias-check case (key LLVM/Rust lesson)

LLVM vectorized this loop with a runtime alias check:

```rust
unsafe fn sort16_blocks(dst: *mut i32, src: *const i32, blen: usize) {
    let mut s = 0;
    while s + 16 <= blen {
        sort16_network_to(dst.add(s), src.add(s));
        s += 16;
    }
}
```

In the real chunk-sort parity, `dst == src` (in-place). The runtime alias check failed when pointers overlapped/equaled, so LLVM took a **scalar fallback** → block sorting at 1M slowed from 2.23 ms to 2.82 ms (~26%). Fix: add a dedicated in-place function:

```rust
#[inline(never)]
unsafe fn sort16_blocks_inplace(p: *mut i32, blen: usize) {
    let mut s = 0;
    while s + 16 <= blen {
        sort16_network_to(p.add(s), p.add(s));
        s += 16;
    }
}
```

and dispatch on `init == a`. GCC vectorized the C in-place version directly; Rust needed this source-shaping.

### Dead-code elimination in microbenchmarks

Timing a function whose output is never read lets LLVM eliminate/simplify work; a Rust `sort16` microbenchmark appeared mysteriously ~0.22 ms until a checksum/sortedness check forced the writes to matter. Always consume results.

### Bounds checks and raw pointer trade-off

- Safe indexing `slice[i]` adds bounds checks unless LLVM proves them; in hot kernels/merges, raw pointers avoid checks.
- Clean file uses safe indexing in merge loops (acceptable cost given simplicity) and raw pointer only in the inner merge/NEON kernel.
- `chunks_exact(4)` + map reads files cleanly with trivial bounds optimizations.

### TLS vs atomics

C `static __thread size_t g_m4_min_total` was mirrored with `thread_local!` + `Cell<usize>` (`const` init) and later replaced with `AtomicUsize` (`Relaxed`) for simpler codegen; merge threshold semantics tolerate this.

### C vs Rust codegen comparison summary

| Aspect | C (GCC) | Rust (LLVM) |
|---|---|---|
| Bubble kernel size | ~0xea8 (unroll pragma) | ~0x1ec rolled; equal/slightly better throughput |
| `rev4_lanes` | single `tbl` | `rev64+ext`; explicit `vqtbl1q_u8` matched |
| Sort16 in-place | vectorized | alias check → scalar fallback; fixed with in-place function |
| Outlining | kept merge64/bitonic separate | initially inline(always); `#[inline(never)]` matched C |
| Function align | `aligned(64)` restored merge speed after code shifts | no stable attr; `--align-all-functions=6` less effective |
| Unrolling | pragma unroll8 helped | manual 2/4/8 slower (spills); rolled kept |
| TLS | `__thread` | replaced with `AtomicUsize` |
| Parity results (in-process) | block 2.220 ms; merge 1M T5 0.939 ms; T1 4.09 ms; 100k T5 0.089 ms | block 2.232 ms; merge 0.951 ms; T1 3.97 ms; 100k 0.090 ms |

✅ **Checkpoint:** Why does a runtime alias check hurt in-place loops? Why is `#[inline(never)]` sometimes a performance win? What does dead-code elimination do to a microbenchmark lacking a sink?

---

## 10. Standard library and language inventory

- **Types/traits:** `i32`, `i64`, `u8`, `u32`, `u64`, `usize`, `isize`, `bool`, `Option`, `Result`, arrays, tuples, references, closures, generics, `Fn`, `Sync`, `Send`, `Copy`, `Clone`, `PartialEq`.
- **Memory:** `std::mem::{transmute, swap, size_of}`, `std::ptr::{null, null_mut, copy_nonoverlapping, write}`, `Vec::{new, with_capacity, copy_from_slice, as_ptr, as_mut_ptr, len, push, drain}`, slices `split_at_mut`, `chunks_mut`, `chunks_exact`, `windows`, `copy_from_slice`.
- **Concurrency:** `thread::{available_parallelism, scope, spawn, Builder, JoinHandle}`, `sync::Mutex`, `sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering}`, `cell::UnsafeCell`.
- **System/IO/time:** `std::env::args`, `std::fs::read`, `std::io::Write::flush`, `std::time::Instant::{now, elapsed, as_secs_f64}`, `std::ffi::c_void`, `std::process::exit`, `extern "C"` FFI.
- **Architecture:** `std::arch::aarch64::*`; `core::arch::asm!`.
- **Formatting:** `println!` / `eprintln!`, format spec `{:10.3}` (width 10, 3 decimals), `{:?}` debug printing rarely used.
- **Attributes/macros:** `#[inline(always)]`, `#[inline(never)]`, `#[derive(...)]`, `#[allow(...)]`, `#![allow(...)]`, `macro_rules!`.
- **Language semantics to remember:** `process::exit` skips destructors/cleanup; `Vec` drops/frees at scope exit; safe indexing panics on out-of-bounds while raw pointers don't; integer overflow in release wraps (debug panics); `panic=abort` avoids unwinding; `usize` pointer differences for same allocation.

---

## 11. Correctness, testing, and a soundness audit checklist

### How correctness is verified

- Inside `main`: `is_sorted` on both output vectors; `merge_copy == bubble_copy` elementwise equality; exit code 1 on mismatch.
- External test scripts: edge sizes `0,1,2,3,5,7,8,9,15,16,17,31,32,33,63,64,65,101,127,128,129,255,256,257,1000,10007`; threads 1,2,3,5; distributions: random, duplicates, sorted, reverse, `INT32_MIN/MAX`.
- Agent verification suites: multiset equality vs `qsort`, thousands of stress runs, ThreadSanitizer clean state for the pool after the epoch fix.
- In-process benchmark harnesses assert sortedness after every repetition (also avoids DCE).

### Soundness audit of unsafe areas

1. **Raw pointer kernels:** in-bounds due to padding equations (`V + BBK + 4` blocks + alignment slack); every offset within allocation; sentinel initialization of all accessed lanes; no overlapping stores within a kernel step.
2. **`ptr::copy_nonoverlapping`:** source/destination are distinct buffers in ping-pong merges or disjoint ranges; `copy_nonoverlapping` callers respect non-overlap.
3. **`static mut` globals:** `G_CPUS`/`G_NCPUS` written before pool creation, read-only afterward; merge scratch and cap touched only by main thread; flags/counters atomic where threads interact.
4. **`UnsafeCell<PoolShared>` + `unsafe impl Sync for PoolWrap`:** the single highest-risk promise. Soundness rests on: main writes tasks only before epoch Release while workers are parked; workers Acquire epoch before reading; main waits for all participants' completed Release/Acquire before next write or shutdown; worker `stop` released with epoch bump; handles joined before pool reinit. Any future change must preserve these edges.
5. **`transmute` masks:** same-size lane arrays to vector types; safe on this target; const compile-time checked size.
6. **NEON intrinsics:** valid pointers and lane indices; no aliasing overlap; table indices semantics verified by tests.
7. **FFI:** ABI-compatible declarations on this target; returned pointers checked (`mmap` vs `usize::MAX`), allocations freed with matching deallocator; no unwinding across FFI.
8. **Pointer-to-index arithmetic:** only within same allocation (merge source/dest arrays); `usize` subtraction order valid.
9. **Rust aliasing:** no `&mut` created while another reference to the same memory is live; raw pointer/`UnsafeCell` used for shared concurrent state; `pool_drain` copies tasks by value before running.

### Sanitizers/testing tools

- ThreadSanitizer on nightly (`-Zsanitizer=thread`) on small inputs/stress loops.
- AddressSanitizer/Miri where applicable (Miri doesn't support arbitrary FFI/asm; use native ASan).
- Stress loops: repeated sorts with varied inputs, sizes, thread counts; verify every output.

✅ **Checkpoint:** List three ways the pool protocol could be broken by an innocent-looking source edit, and the test that would catch each.

---

## 12. The two Rust files compared

| Concept / technique | `sort_parallel.rs` (optimized) | `sort_parallel_simple.rs` (clean) |
|---|---|---|
| NEON intrinsics | P=8 bubble kernel, merge networks, 8-wide streaming merge | P=8 bubble kernel only |
| Unsafe/raw pointers | Extensive (kernels, merges, pool, FFI) | Kernel internals + pointer-based branchless merge only |
| Threads | Persistent pool (`Pool`, atomics, epoch barrier, `Mutex<Vec<JoinHandle>>`) | `std::thread::scope` per call, `split_at_mut`, generic `F: Fn + Sync` |
| Global mutable state | CPU list, pool, merge scratch (`static mut`/`UnsafeCell`) | None (all per-call/local) |
| FFI/libc | Affinity, mmap/munmap, malloc/free, mallopt | None |
| Merge sort | Ping-pong bottom-up + sort16 + bitonic + 8-wide SIMD + merge-path parallel tree + pool | Safe-style ping-pong bottom-up, insertion runs 32, branchless pointer merge, sequential run merge |
| Macros | `do_step!`, `merge_step!`, `cmpxchg_v!`, `bitonic_merge32!`, `cs16!` | None (plain functions/loops) |
| Inlining attributes | Many tuned `inline(always)` / `inline(never)` | Minimal |
| TLS→atomic threshold | `AtomicUsize` | Fixed run 32 |
| Code size | ~1,731 lines | ~418 lines |
| Performance (1M, 5 threads) | merge ~0.95–1.3 ms; bubble ~1 s | merge ~13–16 ms; bubble within 0–5% of optimized |

**Why both matter:** optimized Rust shows how to reach C/ISA limits with localized `unsafe`; simple Rust shows the 80/20 design: keep the dominant hotspot fast (the quadratic bubble kernel), use safe idiomatic code for the secondary stage, and retain ~99% overall runtime with ~4× less code.

✅ **Checkpoint:** Which techniques from the optimized file would you add first to the simple file if merge were the priority, and what complexity/safety costs would each add?

---

## 13. Exercises

1. **Ownership/borrowing:** Rewrite `merge_sort_slice` without the `in_a` bool using two mutable slice references and `std::mem::swap`; explain why the borrow checker rejects the naive version and how reborrowing fixes it.
2. **Unsafe invariants:** For `merge_into` in `sort_parallel_simple.rs`, list all preconditions and show how `merge_level` guarantees them.
3. **Atomics:** In `pool_submit`, what breaks if `epoch.fetch_add(1, Release)` is changed to `Relaxed`? What breaks if `completed` is loaded `Relaxed`?
4. **Macros vs functions:** Rewrite `merge_step!` as an `#[inline(always)]` function operating on pointer refs; inspect assembly and benchmark.
5. **Intrinsics const generics:** Write a Rust function using `vextq_s32::<2>` on a vector loop; verify the immediate appears in assembly. Try passing a variable offset (compile error).
6. **Alias analysis:** Reproduce the sort16 in-place alias fallback: compile both loop variants, inspect for alias-check branches, confirm speed difference and fix.
7. **FFI correctness:** Explain why `mmap`'s return is checked against `usize::MAX` and why `munmap` needs the original pointer/length; what happens on x86-64 Linux (types unchanged?) vs macOS (flags differ?).
8. **UnsafeCell/Sync:** Draw the happens-before graph for `pool_submit`/`pool_worker`/`pool_shutdown`; identify which accesses would race if main didn't wait for `completed`.
9. **Safe vs unsafe merge:** Compare instruction counts/bounds checks in disassembly for safe `merge_into` vs pointer version vs C; relate to measured time.
10. **Design trade-off:** Modify the simple Rust merge sort to parallelize top-level merges with scoped threads (or add a 2-way interleaved branchless merge), measure gain and code-size/safety cost.

---

## 14. Glossary of Rust-specific terms

- **Borrow checker:** compile-time ownership/lifetime checker preventing use-after-free and mutable aliasing.
- **`Copy` / `Clone`:** bitwise-copyable types (`PoolTask`, SIMD vectors) vs explicit duplication.
- **`Send` / `Sync`:** marker traits for thread transfer / shared-reference safety; raw pointers are neither by default.
- **`UnsafeCell`:** the only legal way to mutate through a shared reference; foundation of interior mutability.
- **Interior mutability:** mutation via `&T` through `UnsafeCell`, `Cell`, `RefCell`, atomics, `Mutex`.
- **`static` / `static mut`:** global storage; `static` requires `Sync`/const interior mutability; `static mut` is unsafe.
- **`unsafe fn` / `unsafe {}`:** caller-enforced invariants; blocks mark unsafe operations in edition 2021.
- **Raw pointers / provenance:** `*const T`/`*mut T`; arithmetic/comparison valid only within the same allocation; `offset_from` vs integer casts.
- **`ptr::copy_nonoverlapping`:** memcpy-like copy requiring non-overlapping, initialized memory.
- **`std::mem::transmute`:** same-size bit reinterpretation; usable in const; layout-dependent/unsafe.
- **Const generics:** compile-time parameters (e.g., `vextq_s32::<1>`).
- **Macro hygiene:** definition-site resolution of identifiers; locals must be in scope at definition or passed as macro args.
- **`macro_rules!`:** declarative token macros with fragment specifiers (`ident`, `expr`).
- **`#[inline(always)]` / `#[inline(never)]`:** strong inlining hints.
- **`std::thread::scope`:** scoped threads borrowing locals; no `'static` requirement.
- **`split_at_mut`:** safe split of mutable slice into disjoint halves.
- **`Atomic*` / `Ordering`:** lock-free atomics and memory orderings (`Relaxed`, `Acquire`, `Release`).
- **`core::arch::asm!`:** inline assembly; here `yield` spin hint with compiler barrier.
- **`panic=abort`:** abort on panic, no unwinding/destructors; smaller code.
- **`codegen-units`:** LLVM partitioning; `1` = whole-crate optimization.
- **`target-cpu=native`:** native ISA/scheduling codegen; non-portable.
- **`c_void` / `extern "C"`:** FFI `void` pointer and C ABI declarations; calls are unsafe.
- **Thread-local storage (`thread_local!`)**: per-thread variables; replaced by atomic here.

---

## 15. Further Rust reading

- *The Rust Programming Language* — ownership, borrowing, lifetimes, smart pointers, concurrency.
- *The Rustonomicon* — `unsafe`, `UnsafeCell`, raw pointers, aliasing, FFI, UB.
- `std::arch` / `std::arch::aarch64` docs — NEON intrinsics and target features.
- `std::sync::atomic` docs — memory ordering and happens-before.
- Mara Bos, *Rust Atomics and Locks* — practical atomics and lock-free patterns.
- Rust Reference on `macro_rules!` hygiene and fragment specifiers.
- The rustc book — codegen options (`opt-level`, `target-cpu`, `codegen-units`, `panic`, `llvm-args`).

---

*Companion reading: [OPTIMIZATIONS.md](OPTIMIZATIONS.md) for CPU/algorithm/hardware theory and labs; [C_TECHNIQUES.md](C_TECHNIQUES.md) for the C side of every equivalent.*
