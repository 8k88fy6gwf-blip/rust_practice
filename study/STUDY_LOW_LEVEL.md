# Low-Level Rust Systems — Active Recall Q&A Bank

Memory layout, allocators, atomics and memory ordering, SIMD, syscalls, and measurement. Use with primer 16.

<details><summary>What is alignment, and why does a struct need padding?</summary>
Alignment `a` (a power of two) is a constraint that an address is a multiple of `a`. Each field must sit at an offset aligned to its type, and the total struct size is rounded up to the struct's maximum field alignment. The gaps inserted to satisfy this are padding; `#[repr(C)]` preserves field order/padding, while `repr(Rust)` may reorder fields to reduce padding.
</details>

<details><summary>Why is `Option<&T>` the same size as `*const T`, but `Option<u32>` is not?</summary>
Rust uses niche optimization: if a type has invalid bit patterns (a null reference is never valid), an enum discriminant can be encoded in those unused values. `Option<&T>` uses null for `None`, keeping pointer size. `Option<u32>` has no invalid bit pattern in `u32`, so it needs an extra discriminant (8 bytes) unless wrapped like `Option<NonZeroU32>`.
</details>

<details><summary>What is the difference between Array of Structs (AoS) and Struct of Arrays (SoA), and when does SoA win?</summary>
AoS stores each record's fields together (`Vec<Particle>`); SoA stores each field in its own array (`Vec<f32>` positions, `Vec<f32>` velocities). SoA wins when hot loops touch only a subset of fields or want SIMD: it packs relevant data contiguously, avoids pulling unused bytes into cache lines, and enables full-width vector loads. AoS wins when you operate on whole records together or need simple random access by index.
</details>

<details><summary>What is a cache line, and what are false sharing and cache-line padding?</summary>
A cache line is the unit of transfer between memory and caches, typically 64 bytes (128 on some Apple silicon). MESI-style coherence invalidates entire lines on write. False sharing occurs when threads mutate unrelated variables that share a line, causing coherence ping-pong. Pad per-thread counters to line size (`#[repr(align(64))]`, `CachePadded`) or shard them per core.
</details>

<details><summary>What is the `GlobalAlloc` trait, and what must custom implementations guarantee?</summary>
`GlobalAlloc` has unsafe `alloc`/`dealloc` (defaulting to calling `alloc`), plus optional `alloc_zeroed`/`realloc`. Implementations must return aligned pointers for the `Layout`, return null on failure, deallocate with exactly the same layout, never allocate recursively inside `alloc`/`dealloc` (no panics, no logging allocations), be thread-safe, and uphold Rust's aliasing/provenance rules. `#[global_allocator]` installs one per binary.
</details>

<details><summary>How does a bump/arena allocator work, and what are its trade-offs?</summary>
A bump allocator keeps a large buffer and a current offset; allocation aligns the offset and bumps it by the requested size, giving O(1) allocation and excellent locality. It cannot free individual objects — only reset/free everything at once (unless combined with destructors or scoped sub-arenas). It is ideal for per-frame/per-request/per-parse allocations, ASTs, compilers, and games; bad for long-lived heterogeneous object lifetimes.
</details>

<details><summary>What is `Layout`, and when should you use `try_reserve`?</summary>
`Layout` combines a type's size and alignment (power-of-two alignment), used by `alloc`/`dealloc`/`realloc` and collections (`Layout::array::<T>(n)`). `Vec::push` and `Box::new` abort the process on allocation failure; in fallible contexts (servers, parsers with untrusted sizes) use `try_reserve`/`try_reserve_exact` and handle `TryReserveError` so a huge input cannot crash the process.
</details>

<details><summary>What does `Relaxed` ordering guarantee and not guarantee?</summary>
`Relaxed` guarantees atomicity (no torn reads/writes), coherence per location, and a single modification order for each atomic variable. It guarantees nothing about ordering relative to other memory accesses or other atomics; the compiler/CPU may reorder relaxed operations. It is suitable for counters/statistics where only the eventual value matters.
</details>

<details><summary>Explain `Acquire`/`Release` with a concrete publication example.</summary>
Thread A writes data `x = 42`, then does `flag.store(true, Release)`. Thread B does `flag.load(Acquire)` and, if true, reads `x`. The release store and acquire load that reads it create a happens-before edge, guaranteeing B sees `x = 42`. Without matching orderings (e.g., both `Relaxed`), B could see `flag == true` but stale/undefined `x`, or the compiler could reorder the store.
</details>

<details><summary>What is compare-and-exchange, and why use `compare_exchange_weak` in loops?</summary>
CAS atomically stores a new value only if the current value equals an expected value, returning the observed value on failure. `compare_exchange_weak` may spuriously fail even when equal; it maps efficiently to load-linked/store-conditional architectures (ARM) and is intended for retry loops, where spurious failures are harmless and give the loop a chance to re-read. Use strong CAS for one-shot decisions.
</details>

<details><summary>What is the ABA problem in lock-free stacks, and what are common solutions?</summary>
Thread 1 reads top pointer A; thread 2 pops A, pops B, then pushes A back (possibly reusing the node); thread 1's CAS succeeds expecting A but sets top to the stale next pointer (which may now be freed), corrupting the stack. Solutions: tagged pointers (version counter in upper bits), hazard pointers, epoch-based reclamation (`crossbeam-epoch`), or never freeing/reusing memory until safe. Index+generation handles solve it for arena-based structures.
</details>

<details><summary>Why is a spinlock usually a poor choice, and when is it reasonable?</summary>
Spinning burns CPU cycles and power and performs badly with oversubscription or on single-core systems (priority inversion/deadlock if the lock holder is preempted). It is reasonable for very short critical sections with low contention in kernel/real-time/embedded code, sometimes with `spin_loop()` hints, or in hybrid form (spin briefly then park, as `parking_lot` does). Use `Mutex`/`parking_lot` for general code.
</details>

<details><summary>What is the difference between a Mutex, an RwLock, a spinlock, and a seqlock?</summary>
Mutex gives exclusive access with blocking/parking; RwLock allows concurrent readers or one writer (readers may block writers and vice versa depending on fairness); spinlock busy-waits with an atomic flag (no parking, best for tiny critical sections); seqlock is an optimistic reader-writer scheme where readers retry if a sequence counter changes, giving lock-free reads for read-mostly small data (requires careful memory ordering/atomic data).
</details>

<details><summary>Why does `Vec` use `MaybeUninit<T>` and raw pointers internally, and what invariants must it maintain?</summary>
`Vec` allocates uninitialized capacity once and writes elements into it without initializing unused slots, which is impossible with safe `[T]` until `len` is set. Invariants: `len <= cap`, first `len` elements initialized, pointer aligned to `T` and allocated with `Layout::array::<T>(cap)`, unique ownership, `Drop` drops exactly the initialized elements then frees using the same layout. Violating any causes UB.
</details>

<details><summary>What is the difference between LLVM autovectorization, `std::arch` intrinsics, and portable SIMD?</summary>
Autovectorization lets LLVM detect vectorizable loops (needs provable independence/simple patterns); you write plain safe code and get portable speedups but limited control. `std::arch` intrinsics map directly to CPU instructions (`_mm256_fmadd_ps`) under `#[target_feature]`, with runtime feature detection (`is_x86_feature_detected!`) and `unsafe`; maximum control, x86/ARM-specific. Portable SIMD (`std::simd`, nightly, or `wide`/`pulp` crates on stable) expresses lane-wise math generically across architectures.
</details>

<details><summary>What is FMA (`mul_add`), and why can it change numerical results?</summary>
FMA computes `a*b + c` with a single rounding instead of rounding the product before adding, improving accuracy and throughput (one instruction). Because it avoids intermediate rounding, results differ by ULPs from separate mul+add, and code paths using FMA may not be bit-identical to those that don't; tests should use tolerances unless FMA usage is matched.
</details>

<details><summary>Why are horizontal reductions slower than keeping horizontal partial sums?</summary>
Combining lanes horizontally (`_mm256_hadd_ps`, `reduce_add`) often emits shuffle/add sequences with latency and uop overhead, especially for floats where strict ordering prevents reassociation. Accumulating independent partial sums in separate lanes (`acc[i] += a[i]*b[i]`) keeps full vector throughput and only does one final horizontal reduction, while also increasing instruction-level parallelism.
</details>

<details><summary>What does `mmap` do, and what are the hazards of using it for file I/O?</summary>
`mmap` maps a file's pages into the process address space so reads/writes become memory accesses without `read` syscalls, enabling zero-copy parsing and shared pages. Hazards: SIGBUS if the file is truncated by another process while mapped, page-fault latency (use `madvise`), write visibility requires `msync`, and no automatic endianness/alignment handling. `memmap2` provides a safe wrapper for read-only maps; writable maps need care for races.
</details>

<details><summary>What is `io_uring`, and how does it differ from epoll?</summary>
`io_uring` (Linux 5.1+) is a shared-memory ring interface for asynchronous syscalls: userspace submits SQEs into a submission queue and the kernel posts completions to a CQ ring, with optional SQPOLL kernel thread, registered buffers/files, and multishot operations. It reduces syscall overhead to shared ring updates (and can batch many ops in one `io_uring_enter`). `epoll` only notifies readiness and requires follow-up `read`/`write` syscalls; `io_uring` performs the I/O operation itself, including files and sockets.
</details>

<details><summary>What does `sendfile`/`splice`/`copy_file_range` provide, and what is the sendfile size limit caveat?</summary>
They let the kernel move data between file descriptors (or pipe) without round-tripping through userspace buffers, reducing copies and context switches (e.g., HTTP file serving with sockets). `sendfile` historically caps each call at ~2 GiB (0x7ffff000) on Linux; loop with an offset until done. The kernel may still copy between page cache pages unless pages are spliced directly.
</details>

<details><summary>What is SIMD lane count and why does `#[target_feature]` matter?</summary>
SIMD registers hold multiple lanes (e.g., AVX2: 8×f32 in 256 bits, AVX-512: 16, NEON: 4). Code compiled with `#[target_feature(enable = "avx2")]` may emit those instructions but is UB to call on a CPU lacking them unless runtime-guarded with `is_x86_feature_detected!`; Rust also forbids inlining a `target_feature` function into one without that feature (unless matching). `-C target-cpu=native` enables host features globally but makes binaries host-specific.
</details>

<details><summary>How do you accurately benchmark low-level code?</summary>
Use a statistical harness (`criterion`, `divan`) with warmup and many samples; preallocate inputs outside the timed region; consume outputs with `black_box` to prevent dead-code elimination; pin to a CPU / isolate noise; compare against a baseline on the same machine and check variance/confidence intervals; measure tail latency as well as mean; for multithreaded code measure scaling and use `perf`/`perf c2c` to see cache contention; avoid micro-optimizing before profiling shows the bottleneck.
</details>

<details><summary>What does `perf stat` report that timing alone cannot, and how does it guide optimization?</summary>
Counters like cycles, instructions, IPC, cache references/misses, branch misses, page faults, and stalled cycles. High IPC with memory misses suggests memory-bound (improve locality/vectorize/prefetch); low IPC with high branch misses suggests branchy code or unpredictable data; high dTLB misses suggest huge-page/working-set issues. `perf record`/flamegraphs show where time goes; `perf c2c` detects cache-line contention.
</details>

<details><summary>What is a memory ordering fence, and why is `SeqCst` sometimes necessary even with Acquire/Release?</summary>
A fence (`fence(Acquire/Release/AcqRel/SeqCst)`) orders memory operations without being tied to a specific atomic access. Acquire/Release pairs handle publication between two threads, but some patterns with multiple atomics (e.g., store buffering, Dekker-style mutual exclusion, IRIW visibility) require a single total order across all SeqCst operations/fences to forbid outcomes allowed under weaker orderings. If a proof gets complex, `SeqCst` is often safer; `loom` can test interleavings.
</details>

<details><summary>What are `std::hint::spin_loop` and `std::hint::black_box` for?</summary>
`spin_loop()` emits a CPU pause/yield hint (PAUSE on x86, YIELD on ARM) inside spin-wait loops to reduce pipeline/power penalties and improve hyperthread friendliness. `black_box(value)` is an optimization barrier in benchmarks/tests that prevents the compiler from constant-folding or eliding code based on a known value, so measured work actually happens.
</details>

<details><summary>Why is a packed struct dangerous when taking references to fields, and how do you safely access them?</summary>
`#[repr(packed)]` places fields at unaligned offsets; creating a reference `&field` to an unaligned field is undefined behavior in Rust (and rejected by the compiler where detectable). Access by copying the field value (`let x = s.field;`) or use `ptr::read_unaligned`/`write_unaligned`, or avoid packed structs by using explicit byte buffers with `from_le_bytes`/`to_le_bytes` at exact offsets.
</details>

<details><summary>What is the difference between `#[repr(C)]`, `#[repr(Rust)]`, and `#[repr(transparent)]` when sending data over the network?</summary>
`#[repr(Rust)]` gives no layout guarantee and may reorder/pad/niche-optimize — never serialize it directly. `#[repr(C)]` gives deterministic C layout and padding (still includes padding, which may be uninitialized and must not be sent raw). `#[repr(transparent)]` matches its sole non-ZST field and is for newtypes, not multi-field packets. For wire formats, encode fields explicitly (endianness, fixed widths) or use a format crate; `bytemuck`/`zerocopy` require checks on padding and endianness.
</details>
