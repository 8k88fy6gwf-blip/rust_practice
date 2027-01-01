# Primer 41: Computer Architecture & Systems Performance — From Transistors to Profiling

> How CPUs, caches, pipelines, branch predictors, memory hierarchies, and operating systems actually execute Rust, and how to measure and optimize real programs scientifically.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Digital logic, ISA, pipelines, hazards, branch prediction | [Primer 36 — Hardware & EDA](36_hardware_eda_chip_design.md) |
| 2 | Memory hierarchy, caches, virtual memory, coherence, atomics | [Primer 24 — Operating Systems](24_operating_systems_internals.md) |
| 3 | Performance analysis: counters, profiling, roofline, benchmarks | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 4 | Optimization in Rust: layout, SIMD, allocation, parallelism | `ALG-44`, `ALG-59`, `ALG-89` |

Performance is an empirical science: form a hypothesis, measure with hardware counters, change one thing, verify correctness and repeat. Never optimize by folklore alone.

## From logic to instructions

A CPU fetches instructions, decodes them, executes via functional units, accesses memory, and writes back. Modern superscalar out-of-order cores decode multiple instructions per cycle, rename registers to remove false dependencies, issue to multiple ALUs/load-store/vector units, and retire in order. Speculation (branch prediction + memory disambiguation) hides latency but requires recovery on misprediction.

The instruction set architecture (ISA: x86-64, AArch64, RISC-V) defines registers, instructions, memory model, and ABI. Microarchitecture (pipeline depth, cache sizes, execution ports) is implementation-specific. Compilers exploit the ISA: Rust's `rustc`/LLVM performs inlining, scalar replacement, loop unrolling, auto-vectorization, and code layout; `-C target-cpu=native` enables host-specific features.

Pipeline hazards: data dependencies (RAW/WAW/WAR) handled by forwarding/stalling/renaming; control hazards handled by branch prediction; structural hazards by resource scheduling. Latency is not throughput: dependent adds chain at ALU latency (~1 cycle), independent adds execute in parallel on multiple ports.

## Memory hierarchy and memory models

Memory is a hierarchy: registers -> L1 (~32-64 KiB, ~4-5 cycles) -> L2 (~0.5-2 MiB, ~12-20 cycles) -> L3/shared LLC (~10-100+ MiB, ~30-50 cycles) -> DRAM (~80-300+ ns). Caches are set-associative with line size 64 bytes; accesses exploit temporal/spatial locality and hardware prefetchers. Cache misses, TLB misses, and page faults can dominate runtime.

Key optimizations: structure-of-arrays vs array-of-structs, contiguous allocation, reducing pointer chasing, loop tiling/blocking, prefetching, avoiding false sharing, and cache-aware data structures (`ALG-81`, `ALG-98`). Measure cache misses with `perf stat`/PAPI; use `perf c2c` for coherence issues.

Virtual memory maps virtual addresses through page tables + TLB; huge pages reduce TLB pressure. Concurrency introduces cache coherence (MESI/MOESI) and memory ordering. Rust's atomics expose `Ordering` semantics (`Relaxed`, `Acquire/Release`, `SeqCst`); the C++/Rust memory model defines data-race freedom and happens-before. `loom` explores interleavings; avoid `unsafe` shared mutation without a sound proof.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

// Single-producer flag with release/acquire pairing (illustrative).
static READY: AtomicU64 = AtomicU64::new(0);

fn publish(value: u64) {
    READY.store(value, Ordering::Release);
}

fn consume() -> u64 {
    READY.load(Ordering::Acquire)
}
```

## Performance engineering workflow

1. **Define the metric:** latency (p50/p95/p99), throughput, allocations, cache misses, branch mispredictions, energy, memory high-water mark.
2. **Profile before optimizing:** sampling profilers (`perf record`, `samply`, `pprof`, `cargo-flamegraph`), hardware counters (`perf stat`), allocator profiling, and `tracing` spans. Distinguish CPU-bound, memory-bound, syscall/IO-bound, and contention-bound.
3. **Benchmark correctly:** use warmup, repeated samples, confidence intervals, and isolated inputs (`criterion`, `divan`); prevent dead-code elimination with `std::hint::black_box`; pin CPU frequency/governor and avoid noisy neighbors. Compare against a baseline in the same run.
4. **Model:** roofline analysis (arithmetic intensity vs peak FLOPs/bandwidth), Amdahl's law (serial fraction limits scaling), Little's law (concurrency = throughput × latency), queueing effects at high utilization.
5. **Optimize:** algorithmic complexity first, then data layout/allocations, then vectorization/parallelism, then micro-optimization. Verify with tests and check for regressions on other inputs.

Rust-specific levers: `match`/enums with niche optimization, `#[repr(C)]`/`#[repr(packed)]` care, `SmallVec`/arena allocation, iterators (often vectorize well), `std::arch` intrinsics or `wide`/`std::simd`, `rayon` data parallelism, `crossbeam` queues, `mimalloc`/`jemalloc`, `no_std` embedded, `cargo-bloat`/`cargo-llvm-lines`, LTO/PGO, and codegen-unit tuning. Beware bounds-check overhead: use iterators/slices, `get_unchecked` only with a safety proof and Miri/fuzzing.

## Systems performance beyond CPU

Syscalls and context switches cost microseconds; batching (`io_uring`, `epoll`, vectored I/O) reduces them. Page faults, allocations, and TLB shootdowns hurt latency. Lock contention and false sharing kill multicore scaling; measure with `perf lock`/`lockstat` or custom counters. Numeric precision and NaN/denormal handling can slow SIMD loops. Energy/thermal throttling changes results across runs; pin clocks when benchmarking.

## Rust ecosystem & tools

| Tool / crate | Use |
|---|---|
| `criterion` / `divan` | Statistical microbenchmarks with regression detection |
| `cargo-flamegraph` / `samply` / `pprof` | CPU profiling and flame graphs |
| `perf` (Linux) | Hardware counters, call graphs, cache/cycle counters |
| `criterion-perf-events` | Hardware performance counter integration |
| `wide` / `std::arch` / `std::simd` (nightly) | SIMD kernels |
| `rayon` / `crossbeam` | Data parallelism and lock-free queues |
| `loom` | Exhaustive concurrency model checking |
| `cargo-bloat`, `cargo-llvm-lines` | Code size and monomorphization analysis |
| `dhat` / `heaptrack` | Allocation profiling |

## Testing and reproducibility

Separate correctness tests from performance benchmarks. Always compare optimized code against the original on the same machine and deterministic inputs; record CPU model, compiler version, flags, and governor. Use `black_box` and criterion's statistical analysis; reject noisy results. Run Miri for unsafe code, loom for concurrency, and property tests for invariants.

## Hands-on exercises

1. Write a set-associative cache simulator and compare predicted miss rates with `perf stat` on traversal benchmarks.
2. Implement matrix multiplication naive vs blocked vs SIMD; measure GFLOP/s and roofline intensity.
3. Build a branch predictor simulator (1-bit, 2-bit, gshare) and test on synthetic branch traces.
4. Optimize a hash map / JSON parser / CSV scanner with profiling; record before/after cycles and branches.
5. Produce a flame graph of a multithreaded Rust service and reduce lock contention/false sharing.
6. Analyze an atomic ring buffer with `loom` for memory-ordering bugs.

## Further reading

- [Performance Analysis and Tuning on Modern CPUs (Denis Bakhvalov)](https://easyperf.net/)
- [LLVM Language Reference](https://llvm.org/docs/LangRef.html)
- [Rust `criterion` documentation](https://docs.rs/criterion/latest/criterion/)
- [Linux perf wiki](https://perfwiki.github.io/main/)
- [What Every Programmer Should Know About Memory (Drepper)](https://people.freebsd.org/~lstewart/articles/cpumemory.pdf)
