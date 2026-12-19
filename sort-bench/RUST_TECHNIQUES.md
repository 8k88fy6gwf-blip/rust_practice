# Rust Techniques & Concepts Used in This Project

This is a companion to `OPTIMIZATIONS.md`. That course teaches CPU, memory, SIMD, parallelism, and benchmarking concepts using the C, optimized Rust, and clean Rust implementations. **This document is specifically about Rust**: every Rust language feature, standard-library API, unsafe/soundness technique, FFI bridge, compiler knob, and FFI/macro trick used in `sort_parallel.rs` (the optimized port) and `sort_parallel_simple.rs` (the clean variant), what it does, why it is there, and how to use it safely.

> Files covered:
> - `sort_parallel.rs` — faithful Rust port of the optimized C implementation (~1,731 lines).
> - `sort_parallel_simple.rs` — simplified self-contained Rust version (~418 lines).
> - `generate.py` (Python) creates inputs; the Rust binaries read the same format and print the same CLI output as the C program: `./binary [numbers.bin] [threads]`.

---

## 1. Build and crate setup without Cargo

### What is used

```bash
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o sort_parallel_rs sort_parallel.rs
```

- **Single-file crate; no `Cargo.toml`, no external crates.** Everything comes from `std`, `core`, and the compiler-builtin NEON intrinsics in `std::arch::aarch64`. This keeps the benchmark self-contained and makes builds reproducible with one command.
- **`--edition 2021`** selects the language edition. The files use edition-2021 idioms (`unsafe fn` bodies still require explicit `unsafe` blocks, `std::thread::scope` is available, etc.).
- **`-C opt-level=3`** is LLVM's standard aggressive optimization level (analogous to `-O3` in GCC), enabling loop vectorization, unrolling, inlining, SLP, etc.
- **`-C target-cpu=native`** enables all ISA/scheduling features of the host CPU (on this machine ARM64 with NEON, CRC, AES, etc.). NEON is mandatory on AArch64, so intrinsics compile even without a special flag, but `target-cpu=native` tunes scheduling and enables any additional features. Note: a binary built with `target-cpu=native` may not run on a different CPU model.
- **`-C codegen-units=1`** compiles the entire crate as one codegen unit, giving LLVM a whole-crate view for cross-function optimization and inlining. The default for non-incremental builds is already 16 units; `1` removes barriers between functions like `sort16_network_to`, `merge_seq_to`, and their callers.
- **`-C panic=abort`** makes panics abort the process instead of unwinding. This avoids landing-pad/unwind tables and reduces code around every panicking operation. Our hot paths avoid indexing panics by construction, and the harness expects a failing run to report non-zero exit anyway.
- **No unstable Rust features are used.** Although a nightly compiler is installed, the code itself uses stable APIs. The only nightly-adjacent knobs are standard `-C` codegen options.

### Why it matters

Rust's default build settings (debug mode, 16 codegen units, unwinding, no target-cpu) are unsuitable for performance work. Understanding the exact flags is important because, as in C, compiler code generation differences of 5–25% were observed between innocuous source/flag changes. The clean variant uses the identical command.

### Pitfalls

- `-C target-cpu=native` produces non-portable binaries; for distribution, use baseline AArch64 or runtime feature detection.
- `panic=abort` changes behavior: `catch_unwind` no longer catches panics, and destructors do not run on panic. Be sure your program does not rely on those.
- Without Cargo there is no profile system; you must pass all `-C` flags yourself.

---

## 2. `unsafe` Rust, raw pointers, and manual memory control

### What is used

Rust's core promise is memory safety with compile-time borrow checking. Hot sorting kernels need direct memory access and pointer arithmetic, so the optimized file wraps those operations in `unsafe` functions and blocks:

```rust
#[inline(always)]
unsafe fn avec(base: *mut i32, v: usize, p: usize) -> *mut i32 {
    base.add((v * BP + p) * 4)
}
```

Features used:

- **Raw pointers**: `*mut i32`, `*const i32`, `*mut c_void`, null pointers (`ptr::null()`, `ptr::null_mut()`).
- **Pointer arithmetic**: `.add(n)`, `.sub(n)`, `.offset(n)` (signed offset), casting pointers to/from `usize` for alignment math and index extraction:
  ```rust
  let base = (((mp as usize) + 63) & !63usize) as *mut i32;
  let idx = ((p as usize) - (base as usize)) / std::mem::size_of::<i32>();
  ```
- **Raw memory copy**: `ptr::copy_nonoverlapping(src, dst, count)` — the Rust equivalent of `memcpy`; requires non-overlapping and initialized source; it is immediate UB if ranges overlap (use `ptr::copy` for overlapping ranges).
- **Raw writes**: `ptr::write(ptr, value)` writes without reading/dropping the old value; used when filling task slots in the pool and writing struct fields through raw pointers.
- **`unsafe fn` declarations** and explicit `unsafe { ... }` blocks: in edition 2021, the body of an `unsafe fn` does not silently allow unsafe operations; the calls are still wrapped in `unsafe` blocks, which keeps the unsafe surface auditable with `grep`.
- **Integer/pointer casts**: `t.src as *mut i32` (reinterpreting a const pointer as mutable because the bubble worker mutates the chunk), `mp as usize == usize::MAX` to detect `MAP_FAILED` returned as `-1` cast to a pointer.
- **`std::mem::transmute` in `const` context** for SIMD constant masks, e.g.:
  ```rust
  const NET_M_ALT: uint32x4_t =
      unsafe { std::mem::transmute::<[u32; 4], uint32x4_t>([0, 0xffff_ffff, 0, 0xffff_ffff]) };
  ```
  `int32x4_t`/`uint8x16_t` are compiler SIMD types with the same layout as `[i32;4]`/`[u8;16]`. Transmute in a `const` is evaluated at compile time. If the sizes differ, the compiler rejects it.
- **`std::mem::size_of::<T>()`** for byte offsets.
- **Raw pointer closures/index helper** in `merge_seq_to`:
  ```rust
  let idx = |p: *const i32, base: *const i32| -> usize {
      ((p as usize) - (base as usize)) / std::mem::size_of::<i32>()
  };
  ```
  This mirrors C pointer subtraction but bypasses provenance rules; it is only used for pointers within the same allocation. The safer alternative is `p.offset_from(base) as usize` (also unsafe, requires same allocation).

### Why it matters

- Bounds checking in safe indexing (`slice[i]`) can add comparisons/branches in hot loops and prevent some vectorization. Raw pointer loops let the compiler emit the same tight `ldp/stp`, pointer-increment, and vector code as C.
- The optimized bubble kernel, sorting networks, and merge inner loops are all pointer-based and match or slightly exceed C's throughput.
- `ptr::copy_nonoverlapping` maps directly to the optimized `memcpy` path.

### Safety invariants you must uphold (and where they are upheld)

1. **In-bounds**: every pointer offset must stay within the allocation (or one-past-end for arithmetic before use). The code carefully sizes scratch buffers with sentinel/padding blocks; e.g., the P=8 kernel accesses `(load_block*8 + p)*4` for blocks up to `V + 2`, and allocation is sized for `V + 6` blocks plus 16 extra ints for 64-byte alignment slack.
2. **Alignment**: NEON loads intrinsically handle unaligned element addresses on AArch64; buffers are manually aligned to 64 bytes (`(ptr + 63) & !63`) for cache friendliness, with enough slack in the `Vec`/`mmap` allocation that aligning forward never exceeds bounds.
3. **Initialization**: `ptr::copy_nonoverlapping` and raw reads require full initialization. Merge buffers are allocated uninitialized via `malloc`/`Vec::with_capacity` only where every written output is produced before reading on later levels; scratch sentinel regions are initialized to `i32::MAX`. Careless use of `Vec::set_len` on uninitialized memory would be UB; the code avoids that and instead uses raw allocations/FFI where needed.
4. **Aliasing**: never create a `&mut T` while another reference to the same memory is live. Hot loops use raw pointers within `unsafe` functions to avoid creating aliasing references; the parallel task structure partitions indices so different threads touch disjoint elements.
5. **Thread crossing**: raw pointers are not `Send`/`Sync` by default; the work pool deliberately wraps shared task data in `UnsafeCell` inside a type with a manually justified `unsafe impl Sync` (see §4).
6. **`offset` direction**: `merge_seq_to` moves pointers backward by `nx` elements (`$pa.offset(-(nx as isize))`) only while the loop guard ensures the pointer stays within its input range.

### Common traps

- Treating `as usize` pointer differences as automatically sound when pointers are from different allocations — that is UB in Rust's provenance model (though it works in common implementations); use `offset_from` only on same-allocation pointers.
- Using `ptr::copy_nonoverlapping` on same-array overlapping ping-pong? Our ping-pong buffers are distinct allocations (`a` vs `tmp`/`scratch`), so non-overlapping holds for full-buffer copies; partial merges write disjoint ranges.
- Assuming `unsafe` removes aliasing rules. Rust's `&mut` aliasing model is stricter than C; keep aliasing pointers in raw form across races/overlaps.
- Forgetting that Rust may optimize based on `noalias` of `&mut` parameters. Functions taking `&mut [i32]`/`&mut T` promise exclusivity; raw pointers inside them must not alias other live references. The merge code respects disjoint slice partitions, and kernels use raw pointers without holding conflicting references.

---

## 3. `static`, interior mutability (`UnsafeCell`), and `static mut`

### What is used

- **`static mut` globals** for single-threaded/one-time setup state:
  ```rust
  static mut G_CPUS: [i32; 1024] = [0; 1024];
  static mut G_NCPUS: i32 = 0;
  static mut G_MERGE_SCRATCH: *mut i32 = ptr::null_mut();
  ```
  Access happens through `unsafe` blocks. At the top of the file:
  ```rust
  #![allow(static_mut_refs, dead_code)]
  ```
  because modern Rust lints against creating references to `static mut` (the 2024 edition migration wants raw pointers or synchronization primitives).
- **Interior mutability with `UnsafeCell`** for the persistent work pool:
  ```rust
  struct PoolShared {
      tasks: [PoolTask; MAX_POOL_TASKS],
      ntasks: i32,
      nworkers: i32,
      chunk_a: *mut i32,
      chunk_scratch: *mut i32,
      chunk_out: *mut i32,
  }
  struct Pool {
      shared: UnsafeCell<PoolShared>,
      epoch: AtomicI32,
      next_task: AtomicI32,
      completed: AtomicI32,
      stop: AtomicI32,
      ready: AtomicI32,
  }
  struct PoolWrap(UnsafeCell<Pool>);
  unsafe impl Sync for PoolWrap {}
  static G_POOL: PoolWrap = PoolWrap(UnsafeCell::new(Pool { ... }));
  ```
- **`const` constructors**: `AtomicI32::new(0)`, `UnsafeCell::new(...)`, `ptr::null_mut()`, `Mutex::new(Vec::new())`, `[NULL_TASK; MAX_POOL_TASKS]` all work in `static`/`const` initialization. `PoolTask` derives `Copy, Clone` so const arrays can repeat `NULL_TASK` and pointers can be copied by value.
- **`static` atomics and mutexes**:
  ```rust
  static POOL_INITED: AtomicBool = AtomicBool::new(false);
  static POOL_NWORKERS: AtomicI32 = AtomicI32::new(0);
  static POOL_HANDLES: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
  ```
- **`global_pool()` helper** returns `&'static Pool` via `unsafe { &*G_POOL.0.get() }`.

### Why it matters

Rust forbids shared mutable state at compile time unless you use `UnsafeCell` (the language primitive behind `Cell`, `RefCell`, atomics, mutexes). The work pool must be visible to worker threads and mutated by main/workers under a hand-built synchronization protocol; `UnsafeCell` is the sanctioned escape hatch, and `unsafe impl Sync for PoolWrap` is the programmer's promise that concurrent access is synchronized by the atomic protocol (not by the type system).

`static mut` is used for simple globals that are initialized/accessed in controlled phases (CPU list initialized once before threads; merge scratch only main thread; `G_MERGE_SCRATCH_CAP` etc.), mirroring C globals without imposing atomic overhead.

### Soundness argument for the pool's `UnsafeCell` sharing

The pool is sound only if:

1. Main writes `PoolShared` (`tasks`, `ntasks`, chunk pointers) while all workers are parked spinning on `epoch` and do not read `shared`.
2. Main publishes those writes with `release` semantics via `epoch.fetch_add(1, Ordering::Release)`; workers observe the new epoch with `Acquire` before reading `shared`.
3. Workers finish reading/executing all tasks and signal `completed` (`Release`); main waits until all `nworkers + 1` participants observed (`Acquire`) before overwriting `shared` for the next batch.
4. Shutdown sets `stop` then bumps `epoch` so parked workers wake and exit; main joins all handles.

The type system cannot verify these invariants, so they are documented and exercised by stress tests/TSan. If someone mutated `shared` while a worker was reading it, the code would have a data race (UB), even though Rust would not catch it at compile time.

### Pitfalls

- Creating `&mut *pool.shared.get()` and holding it across a call that wakes workers would violate aliasing/soundness; the code scopes the raw access or uses raw pointer writes (`ptr::write`) when workers could be awake but parked.
- `unsafe impl Sync` is a promise; if the protocol breaks, behavior is undefined. Prefer standard primitives (`Mutex`, channels) unless performance demands a custom pool.
- `static mut` references can alias; keep accesses short and synchronized externally.

---

## 4. Concurrency: `std::thread`, scoped threads, atomics, and memory ordering

### 4.1 Persistent thread pool (`sort_parallel.rs`)

APIs and features used:

- **`std::thread::Builder::new().spawn(move || pool_worker(id))`** creates worker threads with a `move` closure capturing `id: i32`; `.expect("pthread_create failed")` unwraps the `io::Result`. `Builder` is used instead of plain `thread::spawn` to control failure messages/stack options if needed.
- **`std::thread::JoinHandle<()>`** handles stored in `Mutex<Vec<JoinHandle<()>>>`; `pool_shutdown` drains and joins them (`h.join()` returns `Result`, ignored).
- **Atomics**:
  - `AtomicI32` for `epoch`, `next_task`, `completed`, `stop`, `ready`, `ntasks`-adjacent coordination fields.
  - `AtomicBool` for `POOL_INITED`.
  - `AtomicUsize` for `G_M4_MIN_TOTAL` (replacing C `__thread` threshold).
  - `Ordering::{Relaxed, Acquire, Release}` memory orderings:
    - `Release` on `epoch.fetch_add(1)` / `completed.fetch_add(1)` / `ready.fetch_add(1)` publishes prior writes.
    - `Acquire` on loads synchronizes with those releases before reading shared state.
    - `Relaxed` is used for `next_task.fetch_add(1)` because each worker only needs an atomic unique index; task fields are already published by the epoch release/acquire pair, and increments don't order other memory.
- **`fetch_add` returns the old value**; workers do:
  ```rust
  let idx = pool.next_task.fetch_add(1, Ordering::Relaxed);
  if idx >= sh.ntasks { break; }
  ```
- **Spin-wait with CPU hint**:
  ```rust
  #[inline(always)]
  fn spin_yield() {
      unsafe { core::arch::asm!("yield"); }
  }
  ```
  `asm!("yield")` emits the AArch64 yield hint inside a tight loop. (Rust's `std::hint::spin_loop()` also emits an architecture yield hint; inline `asm!` mirrors the C `__asm__ volatile("yield" ::: "memory")`.)
- **`std::sync::Mutex`** protects the join-handle vector only during ensure/shutdown (cold paths), not in the timed hot loop.
- **Epoch participant-arrival barrier**:
  - Workers wait for `epoch != my_epoch`, then drain tasks, then `completed.fetch_add(1, Release)`.
  - Main runs its share of tasks, increments `completed`, and spins until `completed.load(Acquire) >= nworkers + 1`.
  - This replaced an earlier reset-based scheme that had a rare stale-task race.

Why custom pool instead of `std::thread::scope` per merge level in the optimized file? Thread creation/join costs hundreds of microseconds and merge levels can be sub-millisecond; keeping `T-1` threads parked and waking them via an atomic epoch is much cheaper. In the clean simple file, simplicity wins: it uses `std::thread::scope` directly because bubble dominates and merge-level spawning is acceptable there.

### 4.2 Scoped threads and generic closures (`sort_parallel_simple.rs`)

```rust
fn run_on_chunks<F: Fn(&mut [i32]) + Sync>(a: &mut [i32], t: usize, f: F) -> Vec<usize> {
    // split `a` with split_at_mut into disjoint &mut [i32] chunks
    std::thread::scope(|scope| {
        for c in chunks {
            let f = &f;
            scope.spawn(move || f(c));
        }
    });
    bounds
}
```

- **`std::thread::scope`** borrows local variables (`a`, `f`) for the duration of the scope; child threads are guaranteed to be joined before `scope` returns, so borrowed data need not be `'static` and we avoid `Arc`/`Box::leak`.
- **Trait bounds**:
  - `F: Fn(&mut [i32])` = callable via shared reference `&F`, does not mutate captured state.
  - `+ Sync` makes `&F` `Send`, allowing it to be shared across spawned threads.
  - The closure body captures `c: &mut [i32]`. Because `split_at_mut` guarantees each chunk is disjoint, sending `&mut [i32]` to different threads is sound; `&mut [i32]` is `Send` since `i32: Send`.
- **`move` closure** takes ownership of `c` and the copied reference `f = &f` (references are `Copy`).
- **`JoinHandle` not needed explicitly** inside `scope`; the scope automatically joins before returning (a panic in a child propagates when scope exits).

### 4.3 Thread affinity through FFI

`std::thread` has no stable API to pin threads to CPUs, so the optimized file declares libc functions via `extern "C"`:

```rust
extern "C" {
    fn sched_getaffinity(pid: i32, cpusetsize: usize, mask: *mut u8) -> i32;
    fn pthread_self() -> usize;
    fn pthread_setaffinity_np(thread: usize, cpusetsize: usize, cpuset: *const u8) -> i32;
}
```

- **`cpu_set_t` replacement**: glibc's `cpu_set_t` is a 1024-bit mask (128 bytes on this system). Rust uses `let mut set = [0u64; 16];` and sets bit `cpu` with `set[cpu / 64] |= 1u64 << (cpu % 64)`. This is an ABI-level assumption specific to glibc/Linux; a production portable version would use the `libc` crate or `core::ffi` bindings generated from headers.
- **`pthread_t` as `usize`** on AArch64 glibc: `pthread_self()` returns `unsigned long`. Hard-coding `usize` is target/ABI-specific and works here.
- **`c_void`** from `std::ffi::c_void` for `mmap`/`malloc` signatures.
- Every FFI call is inside `unsafe`, and return values are checked or intentionally ignored (`let _ = pthread_setaffinity_np(...)`).
- **`std::thread::available_parallelism()`** is used as the fallback CPU count in `init_cpu_list` and as the default thread count in the simple file; it returns `io::Result<NonZeroUsize>`, handled with `.map(|x| x.get()).unwrap_or(1)`.

### 4.4 Other FFI declarations in the optimized file

- `mmap`, `munmap` for per-chunk page-rounded 64-byte-aligned scratch mappings. In Rust:
  ```rust
  const PROT_READ: i32 = 1;
  const PROT_WRITE: i32 = 2;
  const MAP_PRIVATE: i32 = 0x02;
  const MAP_ANONYMOUS: i32 = 0x20;
  fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
  ```
  Constants and `off_t` (`i64`) are Linux/glibc-specific. `MAP_FAILED` is `(void*)-1`, checked here as `mp as usize == usize::MAX`.
- `malloc`, `free` for merge scratch and bubble temp; `mallopt(-3, 128 * 1024)` to set glibc `M_MMAP_THRESHOLD` (the numeric param `-3` is glibc-specific; a portable program would use libc constants).
- `free` must not be called on null harmlessly? In our code `merge_prepare` calls `free(G_MERGE_SCRATCH as *mut c_void)` where initial pointer is `ptr::null_mut()`, matching C's `free(NULL)` no-op. Rust's global allocator is not involved for these FFI allocations; do not mix them with `Vec` deallocation.
- **FFI panic safety**: unwinding across an FFI boundary is undefined behavior; our main runs all FFI calls on the main thread (no callbacks into Rust from C), and `panic=abort` removes unwinding concerns.

---

## 5. Ownership, borrowing, slices, and the borrow checker in practice

### 5.1 Safe slice operations used in `sort_parallel_simple.rs`

The simple Rust file is mostly safe Rust and demonstrates idiomatic ownership/borrowing:

- **`Vec<i32>`** owns the input copies; `original.clone()` duplicates the loaded data for merge and bubble runs before timing.
- **Slices** `&[i32]`, `&mut [i32]` are borrowed views:
  - `a.chunks_mut(RUN)` yields mutable chunks for insertion-sort base runs.
  - `bytes.chunks_exact(4)` iterates 4-byte groups; `.map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))` builds `Vec<i32>`.
  - `a.windows(2).all(|w| w[0] <= w[1])` checks sortedness.
  - `dst[left..right].copy_from_slice(&src[left..right])` copies ranges with bounds checks.
  - `slice.len()`, `.min()`, `.clamp(1, 64)`.
- **`split_at_mut(take)`** splits `&mut [i32]` into two disjoint mutable slices. This is the key safe primitive that lets you hand disjoint `&mut` chunks to different threads without `unsafe`.
- **Borrow-checker workaround for ping-pong buffers**:
  ```rust
  let mut in_a = true;
  let mut width = RUN;
  while width < n {
      if in_a {
          merge_level(&*a, &mut buf, width);
      } else {
          merge_level(&buf, &mut *a, width);
      }
      in_a = !in_a;
      width *= 2;
  }
  if !in_a {
      a.copy_from_slice(&buf);
  }
  ```
  At any call, one buffer is borrowed immutably and the other mutably. You cannot hold both `&a` and `&mut a`, nor swap `&mut`/`&` bindings of different types in one variable, so the code tracks which buffer holds sorted data with a `bool` and reborrows in each branch. In the optimized file, raw pointers avoid this friction.
- **`merge_all_runs(a: &mut [i32], mut bounds: Vec<usize>)`** passes ownership of the bounds vector, mutates it locally (`next_bounds`), and alternates `merge_run_pairs(&*a, &mut tmp, &bounds)` / `merge_run_pairs(&tmp, &mut *a, &bounds)` using the same `in_a` flag.
- **`run_on_chunks` closure**: `let f = &f; scope.spawn(move || f(c));` — borrowing a local closure and sharing references across scoped threads; no `Arc` needed because the borrow ends at scope exit.
- **`merge_into` pointer fast path**: safe slices are converted with `.as_ptr()`/`.as_mut_ptr()`; the loop bounds still use `.len()`, and the caller guarantees `out.len() == left.len() + right.len()` (from `merge_level` slicing), which is the safety invariant for the raw pointer writes inside.

### 5.2 Why the optimized file drops safe slices in hot paths

In the optimized file, most merge functions take `*const i32`/`*mut i32` and indices `usize`. This avoids:

- bounds checks the optimizer cannot always hoist in branchless/vector loops;
- borrow-checker constraints when pointer ranges overlap or ping-pong (e.g., `merge_range_seq` writes to `dst` while reading `src`, both potentially slices of the same logical array but distinct buffers);
- `&mut` aliasing issues with the work pool (tasks point into shared buffer ranges from multiple workers).

The cost is that all safety obligations are manual; correctness tests and stress tests replace compiler guarantees.

### Common traps

- Trying to split a slice into chunks for threads by slicing indices in a loop on `&mut` — borrowck rejects holding multiple mutable borrows; use `split_at_mut`/`chunks_mut`/`split_first_mut`.
- Calling `Vec::set_len` on uninitialized `i32` memory to avoid zeroing; reading uninitialized data is UB in Rust even if the C code would "work". Use raw allocation (`alloc::alloc`/FFI `malloc`) or initialize; our merge scratch uses FFI/`Vec` correctly.
- `copy_from_slice` panics if lengths differ — in benchmark code, verify slice lengths beforehand (they are structurally equal in merge_level).

---

## 6. Macros (`macro_rules!`) and hygiene

### What is used

The optimized file relies heavily on declarative macros for compile-time unrolled SIMD kernels and networks:

- **`do_step!`** inside `bubble_kernel_p8`: expands one 32-element block step of the two-fused-cycle P=8 kernel. It takes parameters `($ev:ident, $hp:ident, $ld:expr, $st:expr, $do_store:expr)`:
  - `$ev` and `$hp` pass the local state arrays by identifier.
  - `$ld/$st` are block indices (expressions).
  - `$do_store` is a bool literal used in an `if` that constant-folds away in prologue steps (`false`) versus the main loop (`true`).
- **`merge_step!`** inside `merge_seq_to`: one 8-output NEON merge step updating pointer variables `$pa`, `$pb`, `$kp` (declared `mut` by caller). The macro mutates them via assignment; callers invoke it four times per loop (4-way interleaved chains).
- **`cmpxchg_v!`**, **`bitonic_merge32!`** for sorting networks: expand min/max compare-exchange patterns over vector locals `v0..v7`/`l0..l7`.
- **`cs16!(x,y)`** inside `sort16_network_to`: expands scalar compare-exchange on array elements `v[x]`, `v[y]` for constant indices; the fixed network is 60 comparators.
- **`merge_step!`/`cs16!` hygiene behavior**: identifiers used in the macro body resolve at the macro *definition* site. `cs16!` can see `v` because `let mut v = [0i32; 16];` is declared before the macro definition in the same function scope. In `bubble_kernel_p8`, `ev`/`hp` are declared inside the `for _pass` loop *after* `macro_rules! do_step` is defined, so the compiler first rejected bare `ev`/`hp` references in the macro body with "cannot find value `ev` in this scope... not accessible due to macro hygiene." The fix was to pass them as `$ev:ident`/`$hp:ident` arguments rather than relying on outer scope.

### Why macros instead of functions?

- **Full unrolling/constant propagation**: `$do_store` being a literal lets LLVM eliminate stores in the two prologue steps; expressions like `i + BBK + k` are substituted directly; helper macros avoid function-call/borrow overhead and let all vector locals live in registers.
- **Code generation convenience**: the sorting network and merge steps would be verbose and error-prone to write manually; macros keep the source compact while expanding to straight-line vector code.
- **No function-call boundary**: `#[inline(always)]` functions usually work equally well (see the clean simple file, which rewrote `do_step!` as `bubble_step(...)` and achieved the same throughput). Macros are not inherently faster; they were a stylistic/codegen control choice in the optimized port.

### Trade-offs and pitfalls

- Macros are hard to debug; errors point inside expanded code, and variable hygiene surprises (as above).
- Large expansions can blow up compile time/code size and hurt register allocation (LLVM registers a larger live range set in fully unrolled loops). The clean variant's function version is easier to read and equally fast for this kernel.
- Macro arguments that are expressions are re-evaluated every use; pass identifiers or simple expressions to avoid repeated side effects (use `let` bindings if needed).
- Reading disassembly of macro-heavy functions requires mapping addresses back by symbol/loop structure.

---

## 7. NEON intrinsics in Rust (`std::arch::aarch64`)

### Types and signatures

- Vector types: `int32x4_t`, `uint32x4_t`, `uint64x2_t`, `uint8x16_t`, and tuple structs like `uint8x16x2_t(val0, val1)`.
- Loads/stores: `vld1q_s32(*const i32) -> int32x4_t`, `vst1q_s32(*mut i32, int32x4_t)`.
- Arithmetic: `vminq_s32`, `vmaxq_s32`, `vaddq_u32`, `vaddvq_s32` (horizontal add).
- Comparisons: `vcgeq_s32(a,b) -> uint32x4_t` gives all-ones lanes where true.
- Permutes: `vrev64q_s32`, `vzip1q_s32`, `vzip2q_s32`, `vuzp1q_s32`, `vuzp2q_s32`, `vtrn1q_u64`, `vtrn2q_u64`, `vqtbl1q_u8(table, idx)`, `vqtbl2q_u8(tv, idx)`.
- **Const generic immediates**: `vextq_s32::<1>(a, b)` (the `<N>` is a const generic lane offset; Rust syntax differs from C's function-style `vextq_s32(a,b,1)`). Similarly `vextq_s32::<3>` for 3-lane shift.
- **Reinterpret casts**: `vreinterpretq_s32_u8`, `vreinterpretq_u8_s32`, `vreinterpretq_u64_s32`, `vreinterpretq_s32_u64`, `vreinterpretq_s32_u32`.
- **Bitwise select**: `vbslq_s32(mask: uint32x4_t, if_true: int32x4_t, if_false: int32x4_t)`.
- **Vector struct construction**: `uint8x16x2_t(vreinterpretq_u8_s32(mn), vreinterpretq_u8_s32(mx))` for `vqtbl2q_u8`.
- **Const vector constants**: defined at module scope with `transmute::<[u32;4], uint32x4_t>` etc. and referenced directly in intrinsics; LLVM materializes them as constant pool loads or registers.
- **`Copy` arrays of vectors**: NEON vector types implement `Copy`; the kernel uses `[vmin; 8]` and `[[vmin; 8]; 2]` initialized from `vdupq_n_s32(i32::MIN)`.
- **Target API**: NEON intrinsics live in `std::arch::aarch64::*` on AArch64 and are unsafe functions; they map to LLVM NV intrinsics and the same instructions as C's `<arm_neon.h>`.

### What was learned porting C intrinsics to Rust

- `vextq`'s C signature becomes const-generic Rust syntax (`vextq_s32::<2>`).
- `vqtbl2q_u8` needs the `uint8x16x2_t` tuple-struct wrapper; `vqtbl1q_u8` takes a 16-byte index vector built via const `transmute`.
- LLVM sometimes combined C `vrev64 + vext` into a single `tbl`, while Rust kept two instructions; replacing `rev4_lanes` with `vqtbl1q_u8(..., REV4_IDX)` produced the one-instruction table lookup explicitly. (In our merge benchmark, the difference was modest; the big gap was elsewhere — see §9.)
- C `__attribute__((aligned(64)))` has no stable Rust equivalent on functions; `-C llvm-args=--align-all-functions=6` was tested but didn't close the observed gaps.
- `gcc` pragmas (`_Pragma("GCC unroll 16")`) have no direct Rust attribute; the clean kernel uses ordinary constant-bound loops, which LLVM unrolls where profitable. The optimized Rust keeps the rolled outer block loop and matches C per-chunk throughput; manual unrolling in Rust was slower due to spills.
- **Intrinsics require `unsafe`**: the compiler cannot prove preconditions like lane validity/alignment in general; `vld1q_s32` requires a valid non-null pointer for 4 ints.

### Pitfalls

- Misusing `vextq` indices (immediate 0..=3 for 4-lane vectors) or confusing lane order vs byte order for `vqtbl`.
- Assuming NEON always wins: data layout and shuffle count can make scalar branchless code competitive or faster (our early attempts).
- Forgetting `unsafe` wrappers around intrinsics in Rust edition 2021 (`unsafe fn` doesn't make body implicitly unsafe).
- Endianness/layout assumptions when transmuting constants or using byte tables; this code is explicitly AArch64/little-endian oriented.

---

## 8. Optimization attributes and compiler-facing Rust

### Attributes used

| Attribute | Where | Purpose |
|---|---|---|
| `#[inline(always)]` | `avec`, `copy_i32`, `spin_yield`, `pool_drain`, `pool_run_task`, `merge_range_seq`, `merge_path_find`, vector network helpers, etc. | Force inlining of tiny hot helpers; ensure vector ops appear inline in kernels |
| `#[inline(never)]` | `bubble_kernel_p8`, `merge_seq_2w`, `merge_seq_to` (after tuning), `merge64_vec`, `bitonic_merge64_inplace`, `sort16_blocks`/`sort16_blocks_inplace` | Match C outlining decisions, prevent code bloat/register pressure, isolate vectorizable loops so LLVM's alias analysis works in a clean context |
| `#[derive(Clone, Copy)]` | `PoolTask` | Cheap task copying for const arrays and worker reads |
| `#[allow(static_mut_refs, dead_code)]` | crate root | Silence migration/dead-code lints for C-ported helpers |
| `#[inline(never)]` on `merge_seq_to` | optimized | Prevent inlining into many callers (code bloat/icache/register pressure) |

### The in-place `sort16` alias-check story (critical Rust/LLVM lesson)

LLVM's loop vectorizer emitted runtime alias checks for:

```rust
unsafe fn sort16_blocks(dst: *mut i32, src: *const i32, blen: usize) {
    let mut s = 0;
    while s + 16 <= blen {
        sort16_network_to(dst.add(s), src.add(s));
        s += 16;
    }
}
```

For the real chunk-sort parity, `dst == src` (in-place). LLVM's vectorized version had two paths: a fast SIMD path when `dst` and `src` provably don't overlap, and a scalar fallback when the runtime check fails. With in-place pointers the check failed → scalar fallback → block sorting ~26% slower (2.82 ms vs 2.20 ms for 1M). The fix was to add a dedicated `sort16_blocks_inplace(p, blen)` (single pointer, calls `sort16_network_to(p+s, p+s)`) and dispatch on `init == a`. The one-pointer loop lets LLVM prove iterations disjoint per 16-element block and vectorize in place. This is a Rust/LLVM-specific codegen behavior: GCC vectorized the C in-place loop without falling back.

### Dead-code elimination in microbenchmarks

A Rust microbenchmark that timed `sort16_network_to` writing into a `Vec` whose contents were never read produced ~0.22 ms — spuriously fast because LLVM could eliminate or drastically simplify unused writes. Only when the result was consumed (checksum or sortedness assertion) did real timing appear. Always sink results in performance harnesses, in Rust and C alike.

### Bounds checks and safe indexing

- Safe indexing `slice[i]` inserts bounds checks unless LLVM proves them redundant (loop bounds `i < slice.len()` often eliminate them, but not always across complex loops).
- The optimized Rust uses raw pointer arithmetic in hot kernels/merges; the clean Rust keeps safe slices in merge loops and pays a small penalty (the clean merge is intentionally simple anyway) while its bubble kernel uses raw pointers inside the kernel.
- `chunks_exact(4)` + `.map` in file reading is a clean safe pattern where bounds checks are trivially optimized away.

### TLS vs atomics (`thread_local!` → `AtomicUsize`)

C's `static __thread size_t g_m4_min_total` gave each thread a fast TLS variable. The Rust port first mirrored this with:

```rust
thread_local! {
    static G_M4_MIN_TOTAL: Cell<usize> = const { Cell::new(128) };
}
```

and later replaced it with `static G_M4_MIN_TOTAL: AtomicUsize` accessed with `Ordering::Relaxed`. Rationale: `thread_local!` access in Rust may use more elaborate TLS machinery than C's initial-exec `__thread`, and the threshold (64 vs 128) only affects merge granularity, not correctness; an atomic relaxed load/store is a single instruction on ARM64. The perf difference was small but simpler codegen.

### `core::arch::asm!`

Used only for `yield` in spin loops:

```rust
core::arch::asm!("yield");
```

`asm!` is stable on AArch64; no `options(...)` means default compiler memory barrier/side effects, matching the C volatile yield loop's intent. For a pure hint, `std::hint::spin_loop()` is the safe idiomatic alternative (it compiles to `yield`/`pause` as appropriate).

---

## 9. Compiler output comparison: Rust vs C (specific findings)

| Aspect | C (`gcc`) | Rust (`rustc`/LLVM) | Lesson |
|---|---|---|---|
| P=8 bubble kernel size | ~0xea8 bytes (unroll 8 pragma) | ~0x1ec bytes (rolled) after tuning | Code size not speed; per-chunk throughput equal/slightly better in Rust |
| `rev4_lanes` | compiled to single `tbl` | `rev64 + ext` (2 instructions) | Explicit `vqtbl1q_u8` can match; effect on total merge was minor |
| `sort16` in-place loop | vectorized | initial alias check fell back to scalar when `dst == src` | Split into `sort16_blocks`/`sort16_blocks_inplace`; fixed ~26% block-sort gap |
| Hot function outlining | `merge_seq_to`, `merge64_vec`, `bitonic_merge64_inplace` separate | initially `inline(always)` merged into big chunk function | `#[inline(never)]` matched C layout/scheduling |
| Function alignment | `aligned(64)` attribute on four functions | no stable attribute; tried LLVM `--align-all-functions=6` | Layout effects are compiler/toolchain-specific; measure, don't assume |
| Unroll pragmas | `#pragma GCC unroll 8/16` effective for bubble | no attribute; manual unroll slower (register pressure) | LLVM vs GCC scheduling/register allocation differ; rely on measured codegen |
| TLS | `__thread` | `thread_local!` then replaced by `AtomicUsize` | Simpler atomic had adequate cost; avoid complex TLS in hot paths if semantics allow |
| Manual `unsafe` | raw pointers + `restrict` | raw pointers; no stable `restrict` for raw params | Alias assumptions must be built into function structure (in-place vs out-of-place) |
| Merge parity fix | final memcpy eliminated via buffer parity | ported same parity logic | Same algorithm, language-independent |

Parity results after fixes (in-process harnesses): block sort C 2.220 ms vs Rust 2.232 ms; full merge 1M 5-thread C 0.939 ms vs Rust 0.951 ms; single-thread merge Rust 3.97 ms vs C 4.09 ms; 100k merge C 0.089 vs Rust 0.090 ms; per-chunk bubble equal/slightly faster in Rust.

---

## 10. Standard library and language features inventory

A checklist of every notable Rust item used across the two files:

### Language core
- `pub`/`fn`, modules single-file; `const`, `static`, `static mut`; integer types `i32`, `i64`, `u8`, `u32`, `u64`, `usize`, `isize`; `bool`; arrays `[T; N]`; tuples; `Option`/`Result`; `match`, `if let`, `loop`, `while`, `for`, ranges; closures and `move` closures; generics + trait bounds (`Fn`, `Sync`); references/lifetimes (`&'static Pool`); `unsafe impl Sync`; unsafe functions/blocks; raw pointers; `as` casts; `std::mem::{transmute, swap, size_of}`; `std::ptr::{null, null_mut, copy_nonoverlapping, write}`.
- `#[derive(Clone, Copy)]`; attributes `#[inline(always)]`, `#[inline(never)]`, `#[allow(...)]`; `macro_rules!` with `:ident`/`:expr` fragment specifiers and `$` metavariables; `#![allow(...)]` crate attribute.
- `Vec<T>`: `Vec::new`, `with_capacity`, `vec![...]`, `.push`, `.len`, `.as_ptr`, `.as_mut_ptr`, `.copy_from_slice`, `.clone`, `.with_capacity`; `Box` not used; `String` from `env::args`.
- Iterators/adapters: `bytes.chunks_exact(4).map(...).collect()`, `a.chunks_mut(RUN)`, `a.windows(2).all(...)`, `(0..n)` ranges, `.clamp()`, `.max()`, `.min()`, `.map().unwrap_or()`.
- Slices: `&[i32]`, `&mut [i32]`, `.split_at_mut`, `.copy_from_slice`, `.len`, indexing/slicing `left[i]`, `dst[left..right]`; slicing in safe merge code; pointer extraction `.as_ptr()/.as_mut_ptr()`.
- `std::env::args()`; `std::fs::read`; `std::io::Write` for `.flush()`; `std::time::Instant::{now, elapsed, as_secs_f64}`; `std::thread::{available_parallelism, scope, spawn, Builder, JoinHandle}`; `std::sync::{Mutex, atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering}}`; `std::cell::UnsafeCell`; `std::ffi::c_void`; `std::process::exit`; `eprintln!`, `println!` with `{:10.3}` width/precision formatting.
- `core::arch::asm!` for `yield`; `std::arch::aarch64::*` intrinsics.

### Notable semantics
- **`std::process::exit(code)`** terminates immediately without running destructors for locals still alive (at end of `main` this is fine; both files explicitly call exit after flushing/comparison). It returns the required status code (0 success, 1 mismatch/error), which the test scripts check.
- **`Vec<T>` drop**: scratch buffers/merge temp are freed at scope end, measuring allocation/free inside the timed region (timing integrity). The optimized file's main manually frees `G_MERGE_SCRATCH` after the merge timer to avoid affecting the bubble stage's cache; then frees again at program exit (null check + free null is a no-op via C `free`).
- **Panics**: parsing invalid thread argument uses `.unwrap_or(0)` then clamps to 1 (no panic); file errors print and exit. Hot code avoids indexing that could panic (pointer loops) or has structurally valid slice indices.
- **Integer arithmetic**: `usize` indices; release mode wraps on overflow only in `wrapping_*`; our size computations fit in `usize` for realistic `n`; `(len + BBK - 1)` is safe.
- **FFI types**: `c_void` for `void*`; `i64` offset for `mmap`'s `off_t`; `usize` for `pthread_t`; bit-mask arrays mirror `cpu_set_t`. These are Linux/glibc/AArch64 assumptions and are the least portable parts of the file.

---

## 11. Correctness, testing, and soundness audit checklist

### How correctness is checked in these programs

- Inside `main`: `is_sorted` on both output vectors; `merge_copy == bubble_copy` (Rust's `Vec<i32>` `PartialEq` does elementwise comparison); final exit code 1 on any failure.
- External scripts: generated edge files across sizes (`0,1,2,3,...,10007`), thread counts `1,2,3,5`; many agents also ran multiset checks against `qsort` in test harnesses; stress loops and TSan for the pool.
- In-process benchmark harnesses call the sort functions repeatedly with `copy_from_slice(&original)` between reps and assert sortedness, which both checks correctness and prevents dead-code elimination of the timed work.

### Soundness review checklist for unsafe code in this project

- Every `unsafe` block should have an implicit or explicit invariant:
  - pointer in-bounds for count/offset;
  - non-overlap for `copy_nonoverlapping`;
  - alignment/validity for typed loads/stores (int32 is POD; any 4-byte aligned address is valid; NEON `vld1q_s32` accepts unaligned addresses on AArch64);
  - `ptr::write` target not currently initialized/needed (writing fresh task slots);
  - FFI argument ABI matches libc signature, return checked;
  - raw pointer stays within same allocation when using pointer differences;
  - synchronization ordering guarantees no data races on `UnsafeCell<PoolShared>` and `static mut` merge scratch (main-only).
- The `unsafe impl Sync for PoolWrap` is the highest-risk promise; its protocol is documented in §3 and validated with stress tests/TSan.
- `static mut G_CPUS` initialized before threads start; read-only afterwards while workers pin themselves; no concurrent writes.
- `G_MERGE_SCRATCH`/cap accessed only from main thread (merge_sort_parallel/main), and freed after merge phase before bubble phase; no worker uses it afterward (pool workers only run tasks inside `pool_submit` and no merge tasks remain).
- Mmap per-chunk scratch: each chunk task owns its own mapping and chunk slice; no sharing across workers. After `pool_submit` returns (participants barrier), main may `munmap` them safely; all workers are parked again.

---

## 12. Comparing the two Rust files: which concepts appear where

| Concept / API | `sort_parallel.rs` (optimized) | `sort_parallel_simple.rs` (clean) |
|---|---|---|
| NEON intrinsics | yes (P=8 kernel, merge networks, streaming merge) | yes (P=8 kernel only) |
| `unsafe` pointer kernels | extensive | kernel raw pointers + pointer-based safe-slice merge | 
| Custom work pool | yes (`Pool`, atomics, epoch barrier, `UnsafeCell`, `Mutex<Vec<JoinHandle>>`, `Atomic*`) | no — `std::thread::scope` per chunk-sort call |
| `static mut` / globals | CPU list, pool, merge scratch, thread handles | only local state; no global unsafe state |
| FFI/libc | affinity, mmap/munmap, malloc/free, mallopt | none |
| Threads | persistent workers + main | `thread::scope`, `split_at_mut`, generic `F: Fn + Sync` |
| Merge sort | ping-pong bottom-up, Batcher sort16, bitonic networks, 8-wide SIMD, merge-path splits, pool | safe-style ping-pong bottom-up, insertion runs 32, branchless pointer merge, sequential run merge |
| Macros | `do_step!`, `merge_step!`, `cmpxchg_v!`, `bitonic_merge32!`, `cs16!` | none (clean functions/loops) |
| `#[inline]` attributes | many, tuned | a few (`inline(always)` on step, `inline(never)` kernel) |
| `AtomicUsize` threshold | yes (replaces C TLS) | not needed (fixed run 32) |
| Manual alignment | mmap page rounding + 64B base; aligned functions via attrs in C, LLVM experiments in Rust | 64B alignment of Vec scratch computed by offset |
| Code size | ~1,731 lines | ~418 lines |
| Performance | merge ~1 ms, bubble ~1 s per 1M | merge ~13–16 ms, bubble ~same (0–5%) |

### Why both files are educational

- The optimized file shows what it takes to approach the hardware roofline in Rust: intrinsics, raw pointers, custom synchronization, macros, compiler-directed inlining/outlining, FFI for OS-level behavior.
- The simple file shows the 80/20 engineering choice: keep the one truly dominant optimization (the NEON bubble kernel for the quadratic hotspot), use safe scoped threads and readable scalar merge sort for everything else; overall benchmark time remains ~99% dominated by bubble, so end-to-end performance stays within a few percent while the code shrinks by ~4×.
- They demonstrate Rust's dual nature: safe abstractions (`Vec`, slices, scoped threads, closures, iterators) are fast for most code, and localized `unsafe` with clear invariants unlocks C-level kernel performance when needed.

---

## 13. Exercises

1. **Ownership/borrows.** Rewrite `merge_sort_slice`'s ping-pong loop without the `in_a` bool by using two `Vec`s and `std::mem::swap` on `&mut [i32]` references. Why does the borrow checker complain if you try to hold `a: &mut [i32]` and `&mut buf` and swap them? (Hint: reborrow lifetimes.)
2. **Unsafe invariants.** For `merge_into`'s pointer version in `sort_parallel_simple.rs`, list every safety precondition. What happens if `out.len() < left.len() + right.len()`? Can that occur through `merge_level`?
3. **Atomics.** In `pool_submit`, why is `next_task.store(0, Ordering::Relaxed)` safe before `epoch.fetch_add(1, Release)`? What could go wrong if `completed` were loaded with `Relaxed` instead of `Acquire`?
4. **Macros vs functions.** Convert `merge_step!` in `sort_parallel.rs` into an inline function taking mutable pointers. Would LLVM generate the same code? Measure/inspect.
5. **Intrinsics const generics.** Write a Rust function that uses `vextq_s32::<2>` in a loop over a slice and verify the immediate is encoded in the instruction. What happens if you pass a runtime variable instead?
6. **Alias analysis.** Reproduce the in-place `sort16` issue: write both an in-place and out-of-place loop, compile with `-C target-cpu=native -C opt-level=3`, inspect assembly for alias-check branches, and confirm the fix used in the project.
7. **FFI.** Explain why `mmap` returns `*mut c_void` but we immediately cast it to `*mut i32` after alignment. Why must `munmap` receive the original pointer and length, not the aligned pointer?
8. **UnsafeCell/Sync.** Sketch the happens-before edges in the pool's epoch barrier using release/acquire. Identify which accesses would race if `pool_submit` didn't wait for `completed`.
9. **Safe vs unsafe merge.** Compare the clean safe `merge_into` with the pointer version and with the C version. Where do bounds checks appear in assembly? How much time do they cost?

---

## 14. Glossary of Rust-specific terms

- **Borrow checker**: compile-time ownership/borrowing validity analysis; prevents use-after-free and aliasing `&mut`.
- **`Copy`**: types that can be duplicated by simple bit copies; NEON vectors and `PoolTask` are `Copy`.
- **`Send` / `Sync`**: marker traits; `Send` = safe to transfer across threads, `Sync` = `&T` is `Send`. Raw pointers are neither by default, so shared pointer structures need `UnsafeCell` + explicit `unsafe impl Sync` with invariants.
- **`UnsafeCell`**: the only legal way to mutate data through a shared reference; foundation for interior mutability primitives.
- **Interior mutability**: mutation through `&T` via `UnsafeCell`/`Cell`/`RefCell`/atomics/`Mutex`.
- **`static mut` / `static`**: global storage; `static mut` requires unsafe, `static` requires `Sync` or `const`-initialized interior mutability.
- **`unsafe fn` / `unsafe {}`**: marking a function that requires caller-enforced invariants; block permits unsafe operations.
- **Pointer provenance**: the abstract origin/allocation that a pointer belongs to; pointer arithmetic/comparisons across allocations are UB (use `offset_from`/`add` within the same allocation).
- **`ptr::copy_nonoverlapping`**: memcpy equivalent requiring non-overlapping ranges.
- **`std::mem::transmute`**: bit reinterpretation between same-size types; compiling-time const evaluation possible; inherently unsafe and layout-dependent.
- **Hygiene (macro)**: macro identifiers resolve at definition site; local variables cannot be captured implicitly if not in scope there — pass them as macro arguments.
- **`macro_rules!`**: declarative macro system with fragment specifiers (`ident`, `expr`, `ty`) and repetition.
- **`#[inline(always)]` / `#[inline(never)]`**: inlining hints (not mere suggestions for `always`/`never`).
- **Const generics**: compile-time parameters (e.g., `vextq_s32::<1>` lane shifts).
- **`std::thread::scope`**: scoped threads whose child borrows are guaranteed joined before return; no `'static` requirement.
- **`Split_at_mut`**: safe split of `&mut [T]` into disjoint mutable halves; enables safe multithreaded chunking.
- **`Atomic*` / `Ordering`**: lock-free atomics and memory orderings (`Relaxed`, `Acquire`, `Release`, etc.).
- **`Asm!`**: inline assembly macro; used for `yield` spin hint.
- **`Panic=abort`**: codegen mode where panics terminate immediately instead of unwinding; smaller/faster code, no destructors on panic.
- **`codegen-units`**: partitioning of LLVM compilation; 1 gives whole-crate optimization at cost of compile time/memory.
- **`target-cpu=native`**: codegen tuned for the current CPU's ISA and scheduling model.
- **`c_void`**: Rust's FFI-compatible `void` type for raw C pointers.
- **`extern "C"`**: FFI block declaring C ABI functions; calls are `unsafe`.

---

## 15. Further Rust reading

- The Rust Programming Language (book) — ownership, borrowing, lifetimes, smart pointers, concurrency.
- Rustonomicon — `unsafe`, `UnsafeCell`, raw pointers, aliasing, FFI, undefined behavior.
- `std::arch` / `std::arch::aarch64` module docs — NEON intrinsics and target features.
- `std::sync::atomic` docs — memory ordering explanation with happens-before rules.
- Mara Bos, *Rust Atomics and Locks* — practical atomics, memory ordering, lock-free patterns.
- Rust reference on `macro_rules!` hygiene and fragment specifiers.
- Rustc book: codegen options (`-C opt-level`, `target-cpu`, `codegen-units`, `panic`, `llvm-args`).

---

*This document complements `OPTIMIZATIONS.md`; for the CPU/hardware/algorithm theory behind the kernels (pipelines, cache, NEON lane layouts, algorithm complexity, benchmarking methodology), read that course first and use this file as the Rust-specific reference.*
