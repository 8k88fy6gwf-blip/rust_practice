# Primer 16: Low-Level Rust — Memory, Allocators, Atomics & SIMD

> Mechanical sympathy for Rust systems: exact memory layout, allocator internals, atomics and memory ordering, lock-free building blocks, SIMD, syscalls, and measurement. This is the primer for writing kernels, runtimes, databases, and game engines in safe-and-fast Rust.

---

## 1. Memory Layout You Can Actually Rely On

Every Rust value has a size and alignment. Alignment `a` is a power of two; an address of a `T` must be a multiple of `a`. Structs insert padding so each field is aligned and the total size is a multiple of the struct's alignment.

```rust
use std::mem::{size_of, align_of};

#[repr(C)]
struct Packet {
    tag: u8,      // offset 0, size 1
    // 3 bytes padding
    length: u32,  // offset 4, size 4
    flags: u8,    // offset 8, size 1
    // 7 bytes padding to align to 8
    timestamp: u64, // offset 16, size 8
}
assert_eq!(size_of::<Packet>(), 24);
assert_eq!(align_of::<Packet>(), 8);

// Reordering fields shrinks the struct (still repr(C)):
#[repr(C)]
struct PackedPacket {
    timestamp: u64, // 0
    length: u32,    // 8
    tag: u8,        // 12
    flags: u8,      // 13
    // 2 bytes tail padding
}
assert_eq!(size_of::<PackedPacket>(), 16);
```

- `repr(Rust)` may reorder fields and exploit niche optimizations: `Option<&T>` is pointer-sized (null = `None`), `Option<NonZeroU32>` is 4 bytes, `Option<bool>` is 1 byte. Do not depend on layout for data you write to disk or send over the wire.
- `repr(C)` gives C field order and padding; required at FFI boundaries and useful for cache-conscious layouts.
- `repr(transparent)` guarantees identical layout to the single non-zero-sized field; ideal for newtype wrappers over FFI types.
- `repr(packed)` removes padding; taking references to unaligned fields is UB/compile error — use `read_unaligned`/`write_unaligned` and copy values.
- `repr(align(N))` raises alignment (e.g., cache-line alignment).
- Enum layout: a fieldless enum with `repr(u8)` is 1 byte; data-carrying enums use a discriminant + payload, with niche optimization when possible. Measure with `size_of` before assuming.

### Cache Lines and Layout

A cache line is 64 bytes on almost all x86-64/aarch64 CPUs (128 bytes on some Apple silicon). A fetch brings the whole line. Two consequences:

- **Struct of Arrays (SoA)** vs **Array of Structs (AoS):** if a hot loop reads only one field of many structs, SoA avoids dragging the rest into L1 and enables full-width SIMD loads.
- **False sharing:** two threads incrementing separate counters in the same cache line ping-pong the line between cores (MESI invalidations), costing 10–100×. Align per-thread data to 64 bytes (`#[repr(align(64))]`) or use cache-padded crates.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[repr(align(64))]
struct PaddedCounter(AtomicU64);

struct ShardedCounter {
    shards: Vec<PaddedCounter>,
}
impl ShardedCounter {
    fn new(shards: usize) -> Self {
        Self { shards: (0..shards).map(|_| PaddedCounter(AtomicU64::new(0))).collect() }
    }
    fn add(&self, shard: usize, v: u64) -> u64 {
        self.shards[shard % self.shards.len()].0.fetch_add(v, Ordering::Relaxed)
    }
}
```

---

## 2. Allocators: `GlobalAlloc`, Arenas, and Custom Layouts

Rust's allocation API is `std::alloc::{alloc, dealloc, realloc, Layout}`. `Layout` encodes size and alignment; any allocation must be deallocated with the **same layout**. `GlobalAlloc` lets you replace the global allocator (e.g., jemalloc/mimalloc) or build arena/bump allocators.

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAlloc;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: forwarded to the system allocator with the same layout.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `System.alloc` with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;
```

Custom allocators matter when:

- Allocation is on the hot path (parsers, servers, game frames). A **bump/arena allocator** allocates by advancing a pointer and frees everything at once — O(1) allocation, no fragmentation, great cache locality.
- You need alignment guarantees (SIMD, DMA, GPU buffers).
- You want allocation statistics or leak detection.

### Bump Arena in Safe Rust

```rust
use std::cell::RefCell;

struct BumpArena {
    buffer: RefCell<Vec<u8>>,
    offset: std::cell::Cell<usize>,
}

impl BumpArena {
    fn with_capacity(cap: usize) -> Self {
        Self { buffer: RefCell::new(vec![0; cap]), offset: std::cell::Cell::new(0) }
    }

    fn alloc_bytes(&self, len: usize, align: usize) -> Option<&mut [u8]> {
        let start = self.offset.get();
        let aligned = (start + align - 1) & !(align - 1);
        let end = aligned.checked_add(len)?;
        if end > self.buffer.borrow().len() { return None; }
        self.offset.set(end);
        // SAFETY: `aligned..end` is within the initialized Vec buffer and we
        // return a mutable slice tied to `&self` only through interior mutability;
        // see the note below — for a general API use a lifetime-carrying borrow.
        let ptr = unsafe { self.buffer.borrow_mut().as_mut_ptr().add(aligned) };
        Some(unsafe { std::slice::from_raw_parts_mut(ptr, len) })
    }

    fn reset(&self) { self.offset.set(0); }
}
```

Real arenas tie the returned slice lifetime to `&self` without allowing overlapping mutable slices (for example, an arena passed as `&mut Arena<'a>` returning `&'a mut [u8]`, or typed arena crates like `bumpalo`, `typed-arena`, `slotmap`). The important idea: **bulk free** and **bump pointer arithmetic** replace per-object `malloc`/`free`.

### Typed Arena (`bumpalo`-style)

A typed arena owns objects of one type and hands out `&'a mut T`; dropping the arena drops all values. Vec-based arena with indices (`Vec<Node>` + `u32` handles) is even simpler and avoids lifetime entanglement across graph structures. Choose based on whether you need references across the arena or stable integer IDs.

### Allocation Failure and `try_reserve`

`Vec::push` aborts on allocation failure. Use `try_reserve` / `try_reserve_exact` in fallible contexts. `Box::try_new` is unstable but `Vec::try_reserve` is stable. For kernel/embedded, avoid the global allocator entirely (`#![no_std]`, fixed buffers, `heapless`).

---

## 3. Atomics and Memory Ordering

Rust's atomics mirror C++11 memory orderings. A data race is UB, so shared mutation across threads must use atomics or locks.

| Ordering | Guarantees | Typical use |
| :--- | :--- | :--- |
| `Relaxed` | Atomicity + modification order; no ordering with other accesses | Counters, statistics where exact order does not matter |
| `Acquire` (load) | Subsequent reads/writes cannot move before this load; synchronizes with a matching Release | Reader side of lock-free publish, mutex acquire |
| `Release` (store) | Prior reads/writes cannot move after this store; synchronizes with Acquire | Writer side of publish, mutex release |
| `AcqRel` | Acquire on load, Release on store | Read-modify-write operations |
| `SeqCst` | Single total order across all SeqCst ops; strongest | When simplest correct reasoning is worth the fence cost |

**Happens-before:** a Release store to location X observed by an Acquire load from X creates a happens-before edge: everything before the store is visible to everything after the load.

```rust
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::cell::UnsafeCell;

struct Once<T> {
    done: AtomicBool,
    value: UnsafeCell<Option<T>>,
}
unsafe impl<T: Send + Sync> Sync for Once<T> {}

impl<T> Once<T> {
    fn new() -> Self { Self { done: AtomicBool::new(false), value: UnsafeCell::new(None) } }
    fn get_or_init(&self, f: impl FnOnce() -> T) -> &T {
        if !self.done.load(Ordering::Acquire) {
            // This simple version assumes single-threaded initialization or external locking;
            // production code uses `std::sync::OnceLock` or compare_exchange.
            unsafe { *self.value.get() = Some(f()); }
            self.done.store(true, Ordering::Release);
        }
        unsafe { (*self.value.get()).as_ref().unwrap() }
    }
}
```

Better: use `std::sync::OnceLock`, `std::sync::LazyLock`, `std::sync::Once`, or `std::sync::Mutex` for standard cases. Write your own only for lock-free algorithms with a clear correctness argument.

### Compare-and-Exchange (CAS)

`compare_exchange(current, new, success, failure)` atomically writes `new` if the value equals `current`; otherwise returns the actual value. It is the backbone of spinlocks, stacks, and lock-free queues.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

struct SpinLock {
    locked: AtomicUsize, // 0 = free, 1 = held (could also add owner id)
}

impl SpinLock {
    fn lock(&self) {
        while self.locked.compare_exchange_weak(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            std::hint::spin_loop();
        }
    }
    fn unlock(&self) { self.locked.store(0, Ordering::Release); }
}
```

Spinlocks waste CPU under contention; use `Mutex`/`parking_lot` unless critical sections are tiny and non-blocking. `spin_loop` hints the CPU (PAUSE on x86, YIELD on ARM) to reduce power and pipeline penalties.

### ABA Problem and Tagged Pointers

A lock-free stack using raw pointers suffers ABA: a thread reads pointer A, another pops A and pushes A again, the first CAS succeeds on stale assumptions and corrupts the list. Solutions: tagged pointers (pack a counter into upper bits using 128-bit CAS or `AtomicU64` with index+generation), hazard pointers, or epoch-based reclamation (`crossbeam-epoch`). Safe Rust crates for lock-free structures: `crossbeam`, `crossbeam-queue`, `crossbeam-channel`, `parking_lot`, `arc-swap`, `dashmap`, `flume`.

### Memory Model Reading

`Acquire`/`Release` pair on the **same atomic object** establishes synchronization. `Relaxed` gives no ordering at all; operations on different atomics are not ordered unless linked by release/acquire chains or fences. If you cannot justify an ordering with a happens-before diagram, use `SeqCst` or a mutex. Use `loom` to exhaustively test concurrent interleavings.

---

## 4. Unsafe Containers: `MaybeUninit`, Raw `Vec`, and SmallVec

To understand `Vec<T>`, build one:

```rust
use std::alloc::{alloc, dealloc, realloc, Layout};
use std::mem::MaybeUninit;
use std::ptr::{self, NonNull};

struct MyVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> MyVec<T> {
    fn new() -> Self {
        Self { ptr: NonNull::dangling(), len: 0, cap: 0 }
    }

    fn layout(&self) -> Layout {
        Layout::array::<T>(self.cap).unwrap()
    }

    fn reserve(&mut self, needed: usize) {
        if needed <= self.cap { return; }
        let new_cap = (self.cap * 2).max(needed).max(4);
        let new_layout = Layout::array::<T>(new_cap).unwrap();
        let new_ptr = if self.cap == 0 {
            // SAFETY: new_layout has non-zero size because new_cap >= 4.
            unsafe { alloc(new_layout) as *mut T }
        } else {
            let old_layout = self.layout();
            // SAFETY: `self.ptr` is allocated with `old_layout`; new_layout is valid.
            unsafe { realloc(self.ptr.as_ptr() as *mut u8, old_layout, new_layout.size()) as *mut T }
        };
        let Some(new_ptr) = NonNull::new(new_ptr) else { std::alloc::handle_alloc_error(new_layout) };
        self.ptr = new_ptr.cast();
        self.cap = new_cap;
    }

    fn push(&mut self, value: T) {
        self.reserve(self.len + 1);
        // SAFETY: capacity > len, so slot at `len` is in bounds and aligned.
        unsafe { self.ptr.as_ptr().add(self.len).write(value); }
        self.len += 1;
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        if self.cap == 0 { return; }
        // Drop initialized elements in order, then free the buffer.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len));
            dealloc(self.ptr.as_ptr() as *mut u8, self.layout());
        }
    }
}
```

Key invariants: `len <= cap`, first `len` elements initialized, `ptr` points to an aligned allocation of `cap` elements (or is dangling when `cap == 0`), `Drop` runs on initialized elements only. `Vec::set_len`, `Vec::from_raw_parts`, `Vec::into_raw_parts` allow building on `Vec` with less code; still document invariants.

`MaybeUninit<T>` avoids initializing large arrays before filling them; `assume_init` requires all elements initialized. For inline small-vector optimization, store an enum `Inline([MaybeUninit<T>; N]) | Heap(Vec<T>)` or use `smallvec`.

---

## 5. SIMD and Autovectorization

Modern CPUs execute 128/256/512-bit vectors (SSE/AVX2/AVX-512 on x86-64, NEON/SVE on aarch64). Rust offers three levels:

1. **LLVM autovectorization:** write simple slice loops over `f32` with no aliasing surprises; LLVM vectorizes when profitable. Help it with fixed-size chunks, `chunks_exact_mut`, and disabling bounds checks via `zip`.
2. **Portable SIMD (nightly `std::simd`):** explicit lanes independent of target; best cross-platform performance expression once stable, or via `wide` crate on stable.
3. **Platform intrinsics (`std::arch`):** exact control with `#[target_feature(enable = "...")]` and runtime `is_x86_feature_detected!` / `is_aarch64_feature_detected!`.

```rust
// Scalar baseline
fn dot_scalar(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// LLVM-friendly chunked loop: fixed 8-lane chunks let the vectorizer use AVX/NEON
fn dot_chunked(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = [0.0f32; 8];
    let mut ai = a.chunks_exact(8);
    let mut bi = b.chunks_exact(8);
    for (ac, bc) in (&mut ai).zip(&mut bi) {
        for i in 0..8 {
            sum[i] = ac[i].mul_add(bc[i], sum[i]);
        }
    }
    let mut total: f32 = sum.iter().sum();
    let a_rem = ai.remainder();
    let b_rem = bi.remainder();
    for (x, y) in a_rem.iter().zip(b_rem) {
        total += x * y;
    }
    total
}

// x86-64 AVX2 intrinsics with runtime detection
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
unsafe fn dot_avx2(a: &[f32], b: &[f32]) -> f32 {
    use std::arch::x86_64::*;
    let mut acc = _mm256_setzero_ps();
    let n = a.len().min(b.len());
    let mut i = 0;
    while i + 8 <= n {
        // SAFETY: i + 8 <= n, so both loads are in bounds and unaligned loads are allowed.
        let va = unsafe { _mm256_loadu_ps(a.as_ptr().add(i)) };
        let vb = unsafe { _mm256_loadu_ps(b.as_ptr().add(i)) };
        acc = _mm256_fmadd_ps(va, vb, acc);
        i += 8;
    }
    let mut lanes = [0.0f32; 8];
    // SAFETY: `acc` is a valid register, output array is 8 floats.
    unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), acc) };
    let mut total: f32 = lanes.iter().sum();
    for j in i..n { total += a[j] * b[j]; }
    total
}
```

Practical notes:

- **Aliasing:** LLVM cannot always prove `&mut [f32]` outputs don't alias inputs; vectorized code with separate slices and `mul_add` helps. `std::hint::black_box` in benchmarks prevents constant folding; `criterion` warms up and measures statistically.
- **Horizontal reductions** (`_mm256_hadd_ps` etc.) are slower than keeping 8 partial sums and reducing once.
- **Alignment:** `loadu` is fine on modern CPUs; aligned loads matter for older/streaming stores. `#[repr(align(32))]` or `Vec` alignment helpers can help.
- **`f32` vs `f64`, `mul_add` (FMA):** FMA changes rounding (single rounding); do not compare bit-exact results unless the reference also uses FMA.
- **`wide` crate** provides portable `f32x8`, `i32x8`, masks, and reductions on stable; it maps to AVX2/NEON/SSE and is widely used in Candle and compression code.
- **`portable_simd`** on nightly is close to stable; check the current status before building a crate around it.

---

## 6. Syscalls, I/O, and Linux-Specific Low-Level

Rust's `std` wraps common syscalls; for advanced features use `libc`, `rustix` (safe, idiomatic), or `nix`.

- **`mmap`:** map files into memory for zero-copy reads. `memmap2::Mmap` gives a `&[u8]` over a file; beware SIGBUS if the file is truncated concurrently, and `madvise` for huge pages/sequential access. For writes, `MmapMut` + `flush`/`msync`; file locking via `flock`/`fcntl`.
- **`epoll` / `io_uring`:** event-loop and async I/O. `mio` wraps epoll/kqueue/IOCP; `tokio` builds on it. `io_uring` (Linux 5.1+) batches submissions/completions via shared ring buffers (SQ/CQ) and supports registered buffers, fixed files, and multishot operations. Crates: `io-uring`, `tokio-uring`, `monoio`, `glommio`.
- **`sendfile`/`splice`/`copy_file_range`:** kernel-side zero-copy between file descriptors. `sendfile` has a small buffer-size limit (historically 2 GiB) — loop with `offset`.
- **`madvise`:** `MADV_SEQUENTIAL`, `MADV_WILLNEED`, `MADV_DONTNEED`, `MADV_HUGEPAGE` tune page-cache behavior.
- **Huge pages / `MAP_HUGETLB`:** reduce TLB misses for large contiguous arrays (databases, ML tensors). `madvise(MADV_HUGEPAGE)` with THP is easier; explicit hugetlbfs requires configuration.
- **Signals and `sigaltstack`:** signal handlers must be async-signal-safe; use `signal-hook` or `signalfd` instead of doing work in handlers.
- **Process/thread affinity:** `sched_setaffinity` to pin workers; NUMA-aware allocation (`numactl`, `libnuma`) for multi-socket servers.
- **io_uring/registration:** keep an eye on kernel version support; feature-detect before using.

For portable code, isolate OS-specific code behind modules with `#[cfg(target_os = "linux")]` and provide fallbacks.

---

## 7. Measurement and Profiling Discipline

Optimization without measurement is guessing.

- **Wall-clock and CPU time:** `Instant` for elapsed, `std::time` for timestamps. Use `criterion` (statistical, warmup, outlier detection) for benchmarks; `divan` is a lighter alternative.
- **`perf stat` / `perf record`:** cycles, instructions, IPC, cache misses, branch misses, and flame graphs (`cargo flamegraph` wraps `perf`).
- **Cachegrind / Callgrind:** exact simulated cache behavior (slow but informative).
- **`perf c2c`:** false sharing detection via cache-line contention.
- **`/usr/bin/time -v`:** max RSS, page faults, context switches.
- **`dhat` / `heaptrack` / custom `GlobalAlloc`:** allocation counts and lifetimes.
- **`cargo asm` / Compiler Explorer:** check whether hot loops vectorize and what bounds checks remain.
- **Miri:** correctness/UB, not speed.
- **LLVM optimization remarks:** `RUSTFLAGS="-C remark=...` or `-Z` flags on nightly to see inlining/vectorization missed.

Measurement hygiene:

1. Separate setup from timed region; preallocate buffers.
2. Warm up caches/JIT; run multiple iterations and report median/spread.
3. Use `black_box` on inputs/outputs so LLVM cannot elide computation.
4. Pin the CPU or use enough repetitions to average scheduler noise.
5. Compare against a baseline on the same machine and compiler flags; check variance before celebrating a 2% win.
6. For multithreaded benchmarks, measure throughput and scaling, not just wall time.

---

## 8. Practical Build-Tuning Knobs

- `Cargo.toml` release profile: `opt-level = 3`, `lto = "fat"` or `"thin"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- `RUSTFLAGS="-C target-cpu=native"` enables AVX-512/NEON features for the build host; do not ship native-tuned binaries to heterogeneous fleets (use `-C target-feature=+avx2` or runtime dispatch instead).
- `-C target-cpu=x86-64-v3` (AVX2/FMA/BMI) is a reasonable server baseline; runtime `is_x86_feature_detected!` + multiple function versions for hot paths.
- `-C llvm-args=-enable-loopinterchange` etc. are rarely needed; prefer better code.
- Profile-guided optimization (`cargo-pgo`): instrument with a representative workload, then rebuild; 5–15% wins are possible on branchy code.
- BOLT (post-link optimization) on Linux can improve layout for large binaries.

---

## 9. Project Recipes

| Project | Core concepts |
| :--- | :--- |
| Bump arena + typed handles | `Layout`, pointer arithmetic, bulk drop, cache locality |
| Lock-free MPSC ring buffer | atomics, Acquire/Release, false sharing, ABA |
| `MyVec<T>` + `SmallVec` | `MaybeUninit`, `GlobalAlloc`, drop correctness, Miri |
| AVX2/NEON dot product & softmax | intrinsics, runtime dispatch, autovectorization, criterion |
| `io_uring` echo server | SQ/CQ rings, registered buffers, zero-copy, non-blocking |
| Zero-copy binary parser | `#[repr(C)]`, endianness, alignment, fuzzing |
| Custom `GlobalAlloc` profiler | allocation tracking, lock-free stats, integration with tests |
| Work-stealing thread pool | atomic queues, parking/unparking, cache-aware task layout |

---

## 10. Exercises

1. Measure `size_of` and `align_of` for a dozen types (including `Option<&T>`, `Option<bool>`, `Result<u8, ()>`, tuples, enums with payloads) and explain each layout.
2. Reorder the fields of a 24-byte struct to reduce it to 16 bytes; prove with a static assertion or test.
3. Implement a bump allocator for `Copy` values with a `reset()` and test with Miri; then extend it to drop non-`Copy` values.
4. Implement a `MyVec<T>` with `push`, `pop`, `insert`, `remove`, `Deref<Target=[T]>`, and `Drop`; add property tests against `std::vec::Vec`.
5. Write a spinlock and test with two threads incrementing a counter 1M times using `loom`; compare `Relaxed`, `Acquire/Release`, and `SeqCst` with a happens-before explanation.
6. Implement a lock-free bounded ring buffer with `AtomicUsize` head/tail and `UnsafeCell<MaybeUninit<T>>`; verify with Miri and stress tests under `loom`.
7. Write a dot product and softmax in scalar Rust, LLVM-vectorized Rust, and x86-64 AVX2 intrinsics; benchmark all with `criterion` and inspect generated assembly.
8. Detect and fix false sharing: run two threads incrementing adjacent `AtomicU64`s vs `#[repr(align(64))]` padded counters; report throughput and `perf c2c` output.
9. Build an `mmap`-based line counter over a large file and compare against buffered `read` in throughput; handle files > 2 GiB.
10. Write a `GlobalAlloc` wrapper that counts allocations per thread and emits a report at process exit; verify it does not allocate inside `alloc`.
