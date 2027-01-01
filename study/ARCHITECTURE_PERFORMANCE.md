# Computer Architecture & Systems Performance — Active Recall Q&A Bank

Companion to [Primer 41 — Computer Architecture & Systems Performance](../catalogue/primers/41_computer_architecture_performance.md). Drill pipelines, caches, memory ordering, profiling, and Rust optimization.

<details><summary>What is the difference between ISA and microarchitecture?</summary>
ISA is the programmer-visible contract (instructions, registers, memory model, ABI). Microarchitecture is the concrete implementation: pipeline depth, execution ports, cache sizes, branch predictor, and out-of-order machinery.
</details>

<details><summary>What is a data hazard and how do modern CPUs handle it?</summary>
A data hazard occurs when an instruction depends on an in-flight result. Forwarding bypasses results between stages; register renaming eliminates false WAW/WAR dependencies; stalls remain when true latency cannot be hidden.
</details>

<details><summary>Why is branch misprediction expensive?</summary>
The pipeline must discard speculatively fetched/executed instructions and refill from the correct path, costing ~10-20+ cycles plus cache effects. Predictable branches are nearly free.
</details>

<details><summary>What are the main cache locality types?</summary>
Temporal locality reuses the same data soon; spatial locality uses nearby addresses in the same cache line. Hardware prefetchers detect sequential/strided streams to hide latency.
</details>

<details><summary>Why is array-of-structs vs struct-of-arrays a cache-locality decision?</summary>
SoA stores hot fields contiguously so SIMD/vector loops touch fewer cache lines; AoS is better when all fields of one record are accessed together. Profile the access pattern.
</details>

<details><summary>What is false sharing?</summary>
Independent variables modified by different cores share one cache line, causing coherence traffic and ping-pong invalidation. Pad/align hot fields to cache lines or restructure ownership.
</details>

<details><summary>What does Acquire/Release ordering guarantee?</summary>
Release store publishes prior writes so an Acquire load seeing that value observes those writes (happens-before). Relaxed ordering guarantees atomicity and modification order but no cross-variable synchronization.
</details>

<details><summary>What does SeqCst add over Acquire/Release?</summary>
SeqCst imposes a single total order consistent with program order across all sequentially consistent operations, simplifying some algorithms at a cost of stronger fences/restrictions.
</details>

<details><summary>Why can latency not be evaluated without throughput?</summary>
Throughput measures work per unit time across independent operations; latency measures single-operation completion. Out-of-order/pipelined CPUs overlap independent work, so high throughput can coexist with long latency.
</details>

<details><summary>What is arithmetic intensity and the roofline model?</summary>
Arithmetic intensity is operations per byte moved. The roofline model gives min(peak compute, peak bandwidth × intensity); below the ridge point a kernel is memory-bound, above it compute-bound.
</details>

<details><summary>What does Amdahl's law say about parallel speedup?</summary>
Speedup with P processors is bounded by 1 / (s + (1-s)/P), where s is the serial fraction. Even small serial sections cap scaling at high core counts.
</details>

<details><summary>Why use warmup and statistical repeats in benchmarks?</summary>
Caches, branch predictors, frequency scaling, and allocators need warmup to reach steady state; noise and jitter require many samples and confidence intervals to distinguish real changes.
</details>

<details><summary>Why use std::hint::black_box in microbenchmarks?</summary>
The optimizer may otherwise prove results unused and delete work. `black_box` forces the compiler to treat values as opaque inputs/outputs.
</details>

<details><summary>What is the difference between CPU-bound, memory-bound, and IO-bound workloads?</summary>
CPU-bound saturates execution units; memory-bound stalls on cache/DRAM bandwidth/latency; IO-bound waits on disk/network/syscalls. Optimizing the wrong bottleneck yields little gain.
</details>

<details><summary>How does page size affect performance?</summary>
Larger pages (huge pages) cover more memory per TLB entry, reducing TLB misses for large working sets, at the cost of internal fragmentation/allocation complexity.
</details>

<details><summary>Why can allocations dominate Rust program runtime?</summary>
Each heap allocation hits allocator metadata, possible locks, cache misses, and page faults; per-item `Vec`/`String` churn destroys locality. Arenas, reuse buffers, and streaming reduce allocation count.
</details>

<details><summary>What is the point of PGO and LTO?</summary>
Profile-guided optimization uses real execution profiles to improve branch layout/inlining; link-time optimization sees whole-program IR for cross-crate inlining and dead-code elimination, at longer build cost.
</details>

<details><summary>How do Miri and loom complement performance testing?</summary>
Miri detects undefined behavior and invalid aliasing in unsafe code; loom exhaustively checks atomic interleavings. Both protect correctness before tuning performance.
</details>

<details><summary>Name key Rust performance/profiling tools.</summary>
`criterion`/`divan`, `perf`, `samply`, `cargo-flamegraph`, `pprof`, `cargo-bloat`, `cargo-llvm-lines`, `dhat`, `wide`/`std::arch`, `rayon`, and `loom`.
</details>

<details><summary>Why should optimized code retain a baseline comparison?</summary>
Performance regressions are easy and inputs differ; keeping a simple reference implementation in tests/benchmarks catches accidental slowdowns and validates optimized outputs.
</details>
