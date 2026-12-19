# Performance Engineering on Modern CPUs
## A Hands-On Course in Software, CPU, and Hardware Optimization — Built from a Parallel Sorting Case Study

> **What this is.** A self-contained course that teaches how modern CPUs actually execute code, why some "obvious" optimizations fail, and how to engineer software that runs near the hardware's limits. Every idea is tied to a concrete, measured case study: turning a 939-second parallel-in-name-only 1M-element bubble sort into a ~1-second ARM64 NEON implementation, and a 60-millisecond merge sort into a ~1.3-millisecond one — plus a Rust port and a clean simplified rewrite.
>
> **Who it is for.** Programmers who know C, Rust, or a similar language at an intermediate level and want to understand performance at the level of pipelines, caches, SIMD lanes, memory ordering, and compilers. No prior computer-architecture course is assumed.
>
> **How to use it.** Read the modules in order, but keep the lab files open next to the text. Each lesson ends with "Key takeaways", "Common traps", and "Exercises". The final module contains a full lab sequence, quiz, glossary, and reading list.

### The lab repository (the case study)

| File | Description |
|---|---|
| `generate.py` | Python data generator: writes `N` random `int32` values to a binary file |
| `sort.c` / `sort` | Original sequential C bubble-sort vs merge-sort benchmark |
| `sort_parallel.c` / `sort_parallel` | Heavily optimized C implementation (ARM64 NEON, work pool) |
| `sort_parallel.rs` / `sort_parallel_rs` | Faithful Rust port of the optimized C implementation |
| `sort_parallel_simple.rs` / `sort_parallel_simple_rs` | Clean/simple Rust implementation preserving overall benchmark performance |
| `run.sh`, `run_parallel.sh`, `run_parallel_rs.sh`, `run_parallel_simple_rs.sh` | Build/run scripts |
| `numbers.bin` | A 1M-element sample input (4 MB) |

The machine used throughout: ARM64 Linux VM, 5 vCPUs, GCC 15.2, Rust nightly 1.102, Python 3.14. The shared VM was often noisy (other user workloads), which itself became a core lesson in measurement methodology.

### Course outcomes

By the end you should be able to:

1. Explain how pipelining, branch prediction, instruction-level parallelism (ILP), caches, and SIMD shape performance.
2. Estimate whether a loop will be bound by branches, dependency chains, instruction issue, cache bandwidth, memory bandwidth, or synchronization.
3. Read enough assembly and compiler output to diagnose spills, bad inlining, unvectorized code, and alias checks.
4. Design branchless code, cache-friendly data layouts, SIMD kernels, and parallel work-distribution schemes.
5. Distinguish genuine algorithmic improvements from benchmark artifacts, and defend complexity constraints.
6. Design honest benchmarks under noise, including interleaved A/B testing, fresh inputs, microbenchmark isolation, and correctness checks.
7. Write parallel code with correct memory ordering, and recognize race conditions such as stale task fetches and aliasing bugs.
8. Understand the trade-off space between "maximally optimized" (~1,700 lines of Rust) and "clean and simple" (~420 lines) while preserving almost all end-to-end performance.

---

# Part I — Foundations

## Lesson 1 — Performance Thinking: What Are We Actually Measuring?

### 1.1 Latency, throughput, work, and span

Performance is not one number. Four quantities matter:

- **Latency**: wall-clock time for one operation from start to finish (what `clock_gettime` measures in our benchmark).
- **Throughput**: how many operations or bytes complete per unit time (e.g., 13–17 G vector ALU ops/s measured in our bubble kernel).
- **Work (total operations)**: total instructions or comparisons executed across all workers. For our 1M bubble sort, roughly `n²/2 = 5 × 10¹¹` pair compare-exchanges.
- **Span (critical-path depth)**: the longest dependency chain if unlimited processors were available. Parallel speedup is bounded by work/span.

A simple model of runtime:

```
T ≈ max( Work_issue / Issue_rate,  Data_movement / Bandwidth,  Span_latency,  Synchronization )
```

Every optimization in this course attacks one of these terms: reduce work (chunking, better algorithms), improve issue rate (SIMD, unrolling, avoiding stalls), reduce data movement (fusing phases, cache tiling, ping-pong buffers), shorten the critical path (software pipelining, interleaved merge chains), or reduce synchronization (persistent pools, fewer barriers).

### 1.2 The metric chain: algorithm → work → instructions → cycles → time

For a loop, a useful chain is:

1. **Algorithmic work**: `n²/2` compare-exchanges for bubble, `n log n` comparisons for merge sort.
2. **Memory/vector operations**: how many loads, stores, min/max operations the compiler emits.
3. **Instructions**: scalar vs SIMD, branch vs conditional select, loop overhead.
4. **Cycles**: instruction count divided by achieved issue rate, plus stall cycles (dependencies, cache misses, mispredictions).
5. **Wall time**: cycles / clock frequency, modified by OS scheduling, frequency scaling, hypervisor contention, and power limits.

Our own optimization journey is a tour through this chain:

- **Algorithm-level**: sorting 5 chunks of `n/5` instead of one array of `n` cuts bubble's quadratic work by 5× (total `n²/(2T)`).
- **Instruction-level**: replacing unpredictable branches with conditional selects (cmov/csel/smin/smax) gave ~5× at 100k.
- **Dependency-level**: switching from stride-1 bubble passes (store→load dependency) to stride-2 odd-even phases gave ~3.5× per comparison.
- **SIMD-level**: 4-lane NEON min/max does 4 comparisons per instruction.
- **Memory-level**: fusing even+odd phases into one streaming pass halves loads/stores per cycle; cache tiling and per-chunk mappings avoid conflicts and misses.
- **Parallel-level**: 5 threads for the bubble chunks and a balanced parallel merge tree.
- **Synchronization-level**: a persistent atomic work pool avoids repeatedly spawning/joining threads.

### 1.3 Complexity constraints and the "gaming" boundary

The project had a deliberate rule: bubble sort must stay **Θ(n²)** and merge sort **Θ(n log n)**. Why does this matter?

Suppose you split the input into `k` fixed chunks and bubble-sort each. Total bubble comparisons are:

```
k * (n/k)² / 2 = n² / (2k)  = Θ(n²)   for fixed k
```

So chunking by a fixed number `k` (equal to the thread count, 5) preserves the asymptotic complexity while dividing the constant by `k`. But if you let `k` grow with `n` — say `k = n/1000` — the "bubble" stage becomes `O(n)` plus a merge tree, and you have quietly replaced bubble sort with merge sort. Even choosing an arbitrarily large *fixed* `k` (like 10,000) technically keeps `Θ(n²)` asymptotically but shifts essentially all practical work into the merge, which is gaming the intent. We therefore fixed `k = number of threads`. This is a lesson in itself: **complexity claims are only meaningful together with what counts as the algorithm and which parameters are fixed.**

### 1.4 Amdahl's law and its friends

**Amdahl's law** bounds speedup when a fraction `s` of work is serial:

```
Speedup(P) ≤ 1 / ( s + (1-s)/P )
```

If 10% is serial, even infinite cores give at most 10×. In our merge sort, the parallel merge tree has serial components (task creation, barrier waits, final copies); at 1M, merge time fell from ~69 ms single-thread (optimized Rust harness) to ~1 ms at 5 threads — better than 5× apparent scaling because the single-thread path also had different chunking/pool behavior and cache effects, but the ceiling remains constrained by synchronization and by memory bandwidth.

**Gustafson's law** observes that we usually scale the problem size with the machine rather than fixing `n`; for fixed 1M, Amdahl-like reasoning applies.

**Work/span (Brent's theorem)** for parallel algorithms: with `W` total work and span `D`, runtime on `P` processors is in `[W/P, W/P + D]`. Our odd-even transposition over the whole array has work `n²/2` and span `~n`; the chunked version has work `n²/(2T)` and span `~n/T` for the bubble stage plus merge-tree span `O(log T) · merge-time`.

### Lesson 1 — Key takeaways
- Always name the metric: latency, throughput, work, span, cycles, bytes.
- Most optimizations move one of four levers: fewer operations, better issue rate, less data movement, less synchronization.
- Complexity constraints need precise definitions; otherwise constant-factor tricks slide into changing the algorithm.

### Common traps
- Comparing single runs on a noisy machine.
- Measuring one stage while optimizing total runtime (or vice versa).
- Assuming speedup scales linearly with threads.
- Ignoring initialization/allocation/page-fault costs that are inside the timer (see Lesson 4).

### Exercises
1. For `n = 1,000,000` and `T = 5`, compute bubble pair comparisons for one whole array vs five equal chunks. How many total compare-exchanges, and what is the theoretical work ratio?
2. If 4% of a task is serial and the rest perfect, what is the maximum speedup at 5 threads? At infinite threads?
3. In the clean Rust file, merge sort costs ~13 ms and bubble ~1,000 ms. If we speed merge sort up by 10× (to ~1.3 ms), what happens to total runtime? What does this say about where engineering effort should go?

---

## Lesson 2 — How a CPU Executes Your Loop

### 2.1 Pipelines, issue width, and out-of-order execution

A modern ARM64 core is **superscalar**: it can fetch/decode/issue several instructions per cycle (commonly 4–8 wide depending on core), with an out-of-order engine that executes ready instructions while earlier independent ones wait. Key consequences:

- **Instruction-level parallelism (ILP)**: independent operations overlap. A loop with 4 independent adds can run ~4× faster than a chain of 4 dependent adds, even on one core.
- **Latency vs throughput**: an instruction may have latency (say 4 cycles for an integer ALU op, 10+ cycles for a load) but a throughput of 1/cycle or higher. Keep enough independent work in flight to cover latencies.
- **Register file pressure**: vector code has 32 NEON registers (`v0`–`v31`, 128-bit each). Trying to keep too many vectors live forces **spills** to the stack, turning registers into memory traffic.

Our P=8 bubble kernel was explicitly analyzed for this: with P=8 streams and 2 fused cycles it achieves a tight loop with no vector spills; increasing fused cycles to 3–4 or streams to 10+ caused heavy spilling and slowdowns. “More aggressive” was not better.

### 2.2 Dependencies: the hidden serialization in "parallel" code

Three dependency kinds:

- **Read-After-Write (RAW)** true dependency: `a = x + 1; b = a * 2;`
- **Write-After-Read (WAR)** / **Write-After-Write (WAW)**: handled by register renaming on out-of-order CPUs.
- **Memory dependencies**: the CPU must preserve load/store ordering to the same address unless it can prove independence. **Store-to-load forwarding** lets a load immediately after a store read the stored value, but it adds latency (~4–5 cycles on many cores) and creates a serial chain if every iteration stores an address the next iteration loads.

This is exactly why classic stride-1 bubble sort was 3.5× slower per comparison than odd-even phases:

```c
/* stride 1: iteration i+1 loads a[i+1], which iteration i just stored */
for (size_t i = lo; i + 1 < end; i++) cmp_swap(a, i);

/* stride 2: consecutive pairs are disjoint, so iterations do not depend */
for (size_t i = lo; i + 1 < hi; i += 2) cmp_swap(a, i);
```

In the stride-2 loop, iteration `k` touches `a[2k], a[2k+1]`; iteration `k+1` touches `a[2k+2], a[2k+3]`. There is no cross-iteration dependency, so the CPU can overlap multiple iterations and even vectorize them. We fused this observation with the odd-even transposition algorithm: alternating even/odd disjoint pair phases is both **parallelizable across threads** and **friendly to ILP/SIMD within a thread**.

### 2.3 Branch prediction: the 50% misprediction disaster

Conditional branches are speculated using a branch predictor. On random data, a comparison like `a[i] > a[i+1]` is ~50% true/false, which is effectively unpredictable. Each misprediction flushes the pipeline and costs roughly 10–25 cycles on modern cores. For several hundred million compares, this dominates.

The fix — **branchless compare-exchange** — has no data-dependent control flow:

```c
int swapped = x > y;
a[i]     = swapped ? y : x;   // conditional select (csel/cmov)
a[i + 1] = swapped ? x : y;
```

At 100k elements, this changed single-threaded bubble from ~4.08 s to ~0.78 s (~5.2×). It also enables SIMD: `smin`/`smax` do the same thing on 4 lanes at once with no branches.

**When branches are fine:** predictable patterns (sorted input, fixed loop bounds), cold code, or when a branch skips substantial work. Early-exit on random data in bubble sort was rejected: random arrays need ~99.6–99.8% of the worst-case `n` phases, so swap tracking only added overhead. This is a recurring theme: **measure data-dependent algorithms on realistic data distributions**.

### 2.4 Instruction mix and issue rate

Our final bubble kernel's inner step processes a 32-element block for two odd-even cycles with about:

- 32 `vmin`/`vmax` vector ALU instructions (8 per cycle computation phase ×4 phases across two cycles),
- 4 `vext` shuffle instructions,
- loads/stores for 8 stream vectors per block.

At 4 lanes per vector, the theoretical minimum is **0.5 vector min/max per scalar compare-exchange**. Measured throughput was ~13.7–15.8 G min/max ops/s against an estimated issue peak of ~13–17 G/s, i.e. ~97% of the vector instruction-issue roofline. When you reach that point, the only remaining wins are fewer operations, not "writing it tighter".

### 2.5 Clock frequency, power, and virtualization

Performance in real environments also depends on:

- **Dynamic frequency scaling and thermal limits**: sustained vector workloads can lower clocks; shared VMs may schedule other tenants on the same physical resources.
- **vCPU topology**: 5 vCPUs may map to physical cores or hyperthreads unpredictably. In our environment `Thread(s) per core: 1`, `Core(s) per cluster: 5`, but hidden cache sizes and host contention made timings vary 2× or more.
- **Pinning**: binding threads to distinct CPUs (`pthread_setaffinity_np`) reduced migration and some variance; for bubble chunks it was kept in optimized versions, omitted in the simple version without a major penalty.

### Lesson 2 — Key takeaways
- The CPU overlaps independent work; feed it independent chains and avoid long dependency paths.
- Memory ordering and store-to-load forwarding create hidden serial chains; stride-2 disjoint loops avoid them.
- Branch misprediction is often the single largest scalar bottleneck; replace 50/50 branches with conditional selects or SIMD min/max.
- Roofline reasoning: find whether you are bound by issue width, dependency latency, memory bandwidth, or synchronization.

### Common traps
- Assuming `-O3` fixes everything; LLVM/GCC make different trade-offs and sometimes generate worse code after a small source change.
- Unrolling "because unrolling is faster": it can increase register pressure and spills (we measured manual unrolling of the P=8 kernel at 2/4/8 to be slower in Rust).
- Using `volatile` or atomics in hot data loops (kills optimization).
- Measuring peak throughput on data that fits in L1 and assuming it holds for 4 MB arrays.

### Exercises
1. Rewrite a conditional swap loop in branchless form. Why does the compiler sometimes still emit a branch? (Hint: NaN for floats, signed vs unsigned, compiler flags, `if` with side effects.)
2. Construct a loop with an accidental loop-carried dependency (e.g., sum accumulating in one variable). How would you add ILP? (Hint: multiple accumulators.)
3. Estimate cycles for 1M bubble compare-exchanges at ~13.7 G vector min/max/s vs a scalar branchy implementation with 50% mispredictions at ~25 cycles each.

---

## Lesson 3 — The Memory Hierarchy

### 3.1 Caches in one page

A cache stores recently used data in fixed-size **cache lines** (typically 64 bytes on ARM64, though our VM hides exact geometry). Access hits in L1 (~3–4 cycles), L2 (~10–20), L3 (~30–50), and DRAM (~100–300+ cycles) vary across chips. Caches are set-associative: an address maps to a set; multiple lines can live in a set; conflicts cause evictions.

Key effects relevant to this project:

- **Spatial locality**: sequential scans stream through cache lines efficiently; prefetchers recognize strides.
- **Temporal locality**: data reused quickly stays in cache. Cache tiling (sorting 8192-element blocks fully before merging top levels) keeps each tile hot across all internal merge levels.
- **Cache set/bank conflicts**: two threads scanning buffers whose addresses differ by a problematic stride can hammer the same sets or banks. In the project, allocating all five chunks' scratch in one contiguous mapping made the 5-thread bubble kernel ~2× slower than giving each chunk its own page-rounded `mmap`; separate mappings changed the address interleaving across sets/banks. (Exact cache geometry was unknown; the effect was measured directly.)
- **False sharing**: two threads writing to different variables that share a cache line bounce the line between cores, costing 10s–100s of cycles. Per-thread flags were padded to 64 bytes; contiguous chunk assignments avoid boundary false sharing except at the few boundary elements.

### 3.2 Memory traffic of bubble sort

A naïve two-phase odd-even implementation streams through the entire array once per even phase and once per odd phase, reading and writing every element each time. At `n = 1M`, one full sweep is 4 MB read + 4 MB written; there are ~`n` phases. That is terabytes of traffic over a 1-second run.

Two attacks were used:

1. **Fusion**: combine the even and odd phases of one cycle into a single streaming pass (each element read/written once per cycle instead of twice). Early scalar fusion failed because of a serial carry dependency; the vectorized P=8 kernel succeeded because it processed 32-element blocks with a pipelined state, keeping the algorithm exact while halving traffic.
2. **Chunking**: sort five chunks independently. Each thread scans only its own 800 KB chunk, which also improves locality; the final merge traverses each element only a few times.

Note the subtlety: the final kernel was reported by its authors to be **primarily ALU-bound** (L1-resident vs streaming differed only ~3% in a microbenchmark) — fusion's main win in the final kernel was enabling fewer shuffle instructions and better register reuse, not dramatically less DRAM traffic. Always check which roof you are hitting; don't optimize memory blindly.

### 3.3 Allocators, page faults, mmap, and huge pages

- Large `malloc` allocations (like 4 MB buffers) in glibc are usually served via `mmap`, which returns zeroed pages that are **faulted in on first touch**. First-touch page faults can cost milliseconds for a 4 MB buffer — significant compared to a 1.3 ms merge sort.
- `mallopt(M_MMAP_THRESHOLD, 128*1024)` prevents glibc's dynamic threshold from rising after large frees, keeping the per-chunk bubble scratch as fresh page-aligned mmap regions (measured faster than recycled heap memory for that streaming kernel).
- **Pre-touching scratch** (writing one byte per page) before the timer gives apparent speedups but is a **timing-integrity violation** if the baseline paid those faults inside the timed region. In the optimized Rust/C files, scratch preparation stays inside the timed sort call (except pool creation, which was the original harness convention).
- **Huge pages / THP / `MAP_POPULATE`** were tried: neutral or slower in this environment. TLB pressure for sequential 4 MB scans was evidently not the bottleneck, and pre-faulting added cost.

### 3.4 Streaming hints, alignment, and code placement

- 64-byte alignment of buffers and hot functions was used. Aligned vector loads/stores and code alignment can matter (see Lesson 11 on the Rust port and function alignment experiments), but only some alignment changes were real wins; always measure.
- **Write-allocate**: stores bring cache lines into cache; unconditional branchless stores every pair dirty cache lines even when no swap occurs. Removing them would require branches (bad on random data); in our workload the vectorized writeback was still fastest.
- **Non-temporal stores** were not used: data is reused throughout the sort, so bypassing cache would hurt.

### Lesson 3 — Key takeaways
- Caches reward sequential access, reuse, and tiling; they punish false sharing and address conflicts.
- Page faults and allocator behavior belong to your performance model, not just algorithm textbooks.
- Cache geometry may be hidden in clouds/VMs; infer effects experimentally rather than assuming textbook numbers.
- Keep memory traffic measurements tied to the actual bottleneck (ALU vs memory vs latency).

### Common traps
- Allocating one big shared scratch region for multiple threads doing synchronized identical strides (cache-set/bank interplay).
- Warming up/pre-touching data outside the benchmarked region without running the same setup for the baseline.
- Assuming huge pages always help.
- Mixing up latency (one pointer chase) with bandwidth (streaming scans).

### Exercises
1. Why does sorting 8192-element tiles keep data in cache better than running a global bottom-up merge across all 1M elements?
2. Design a false-sharing microbenchmark: two threads increment adjacent `AtomicUsize` vs padded counters 64 bytes apart. Predict the result and test it.
3. What changes in the benchmark if scratch allocation is moved before `t0 = Instant::now()`? List both the measured effect and why it is or isn't fair.

---

## Lesson 4 — Measurement Science and Honest Benchmarking

### 4.1 Noise is the enemy

Our machine was a shared 5-vCPU VM with other workloads (pytest at ~100% CPU, browser processes). Consequence: the same program varied from ~1.0 s to ~2.1 s on the 1M bubble stage; merge varied from ~1 ms to several milliseconds. Lessons learned:

- **Single runs lie.** Use many repetitions and report min/median/percentiles.
- **Interleave A/B runs** (alternate baseline and candidate in randomized order per round) so slow periods hit both equally. Compute paired ratios (`cand/base`) and take their median.
- **Pin threads** where the environment is noisy to reduce migration variance.
- **Isolate stages** with in-process repeated-call harnesses (calling `merge_sort_parallel` 100–2,000 times in one process) so sub-millisecond kernels can be measured despite process startup and scheduling noise. Harness results must keep setup semantics equal for C and Rust.

### 4.2 Fresh inputs, not one fixed sample

Early rounds reused a single fixed `numbers.bin` and `t_100k.bin`. The user rightly caught this: optimizing/benchmarking on one fixed random sample risks overfitting (even if sorting's operation count is data-independent in our branchless code, cache/branch/timing behavior can vary). The corrected protocol:

- Generate a **new random file** every paired A/B round (`generate.py` with a fresh seed or OS randomness).
- Run baseline and candidate on the same fresh file.
- Validate across multiple fresh files (e.g., 10+ fresh 100k files, 4+ fresh 1M files, several repetitions each).
- Reject outliers; require a consistent >3% paired median improvement.

This protocol caught two false leads: agent 10's retuned merge constants looked faster in a small sample but did not replicate (>3%) in a larger fresh-file test; agent 14's large-chunk bubble tweak was only ~1.9% median (below threshold) and was not adopted.

### 4.3 Correctness is part of performance

Speed with wrong output is worthless. Every version was checked for:

- **Sortedness** of both output arrays.
- **Output equality**: bubble and merge outputs identical (ensures no element loss/duplication).
- **Multiset equality vs `qsort`** in agent harnesses.
- **Edge cases**: `n = 0, 1, 2, 3, …` odd/tiny sizes, non-multiples of tile/vector sizes, duplicates, sorted, reverse-sorted, `INT32_MIN`/`INT32_MAX`.
- **Thread counts 1–5** (and larger in stress tests), plus stress loops and ThreadSanitizer for the concurrent pool.

A subtle concurrency bug (stale task fetch after the pool reset its queue) produced rare mismatches; the fix was an epoch/participant barrier. A subtle Rust codegen issue (sort16 scalar alias fallback) produced correct but 26%-slower results until isolated. Both show why rigorous verification is continuous, not a final checkbox.

### 4.4 Timing integrity rules

When comparing implementations:

- All work a sort call requires (scratch allocation, page faults, thread creation unless part of a shared pool established by the harness before timing) stays inside the timed region for both baseline and candidate.
- Don't move setup to `main` before the timer to "win" a benchmark.
- Don't change dataset difficulty between candidates.
- Don't change complexity or violate the stated algorithm rules (e.g., secretly swapping bubble for merge).

### 4.5 The experimental loop

Our autonomous optimization campaign ran 14 independent agents in rounds. Each fresh agent received the current best source and attempted improvements; candidates were adopted only after independent reproduction (fresh inputs, paired A/B, correctness). Improvements were found repeatedly (NEON bubble layouts, merge networks, pool design), then tapered off as both kernels approached hardware issue limits. The loop was capped at agent 14 after two final unsuccessful rounds (agent 13 no improvement; agent 14 ~1.9% median, below threshold), though the strict "three consecutive failures" condition had not yet been reached.

### Lesson 4 — Key takeaways
- Measure with repeated, interleaved, paired trials on fresh random inputs.
- Separate noise from signal with min/median and paired ratios; isolate kernels with in-process harnesses.
- Enforce correctness and timing integrity before believing any speedup.

### Common traps
- Optimizing to a benchmark's noise (accepting a "win" that doesn't replicate).
- Reporting best-case numbers without noting variance or competing load.
- Changing the dataset or moving setup outside the timer.
- Confusing median improvements on one input with general speed.

### Exercises
1. Design an A/B experiment to detect a 5% improvement in a 1 ms kernel under ±50% noise. How many paired samples? Why does a paired design help?
2. Write a checklist to review a benchmark claim for timing-integrity violations.
3. Why is `n=0` and `n=1` testing important for pointer/mmap/threading code? (Hint: zero-length allocations, tasks with empty ranges, barrier participation.)

---

# Part II — Algorithms and Parallelism

## Lesson 5 — Sorting Theory You Need for Kernel Work

### 5.1 Comparison lower bound and why algorithms matter

Any comparison-based sort requires **Ω(n log n)** comparisons in the worst case (information-theoretic decision-tree argument: `n!` permutations require `log₂(n!) ≈ n log₂ n − 1.44n` bits). Merge sort achieves `O(n log n)`; bubble/insertion have worst-case `Θ(n²)`.

For `n = 1,000,000`: `n²/2 = 5×10¹¹` pair compare-exchanges vs `n log₂ n ≈ 2×10⁷` — a factor ~25,000 in work. Even perfect SIMD/parallel constant-factor engineering can't close an asymptotic gap of that size; that's why the final benchmark still shows merge sort ~800–1000× faster than bubble sort, and why "optimizing bubble" is an exercise in constant-factor and parallel engineering, not in beating merge sort.

### 5.2 Bubble sort and odd-even transposition

Classic bubble sort repeatedly scans adjacent pairs and swaps out-of-order neighbors. It is inherently serial per pass because pair `(i, i+1)` overlaps `(i+1, i+2)`.

**Odd-even transposition sort** alternates:

- even phase: pairs `(0,1), (2,3), (4,5), …`
- odd phase: pairs `(1,2), (3,4), (5,6), …`

Within a phase, every pair is disjoint — parallelizable with no locks on the data. Why does it sort?

- **0-1 principle:** A comparison network sorts all inputs iff it sorts all 0-1 inputs. For odd-even transposition, consider any 0-1 input: each phase moves 0s left across boundaries and 1s right; after `n` phases all 0s precede all 1s.
- Equivalently, after `k` phases, every element is within `k` positions of its final sorted position; after `n` phases it is sorted.
- **Phase count:** at most `n` phases; one even+odd cycle is 2 phases; with `K` cycles fused per memory pass, passes = `ceil(ceil(n/2)/K)` (our final kernel uses `K=2`, so `ceil(ceil(n/2)/2)` passes over the chunk). This worst-case fixed pass count allows removing swap flags entirely from the hot loop.

Odd-even transposition performs the same worst-case `Θ(n²)` comparisons as bubble and is a genuine bubble-sort-family algorithm; it is also vectorizable because each phase is a stride-2 disjoint access pattern.

### 5.3 Merge sort

Bottom-up merge sort:

- Treat the array as `n` runs of length 1 (or sort small runs directly with insertion sort / a sorting network).
- Repeatedly merge adjacent runs of width `w` into runs of width `2w`.
- Each level does `O(n)` work and there are `O(log n)` levels: `O(n log n)`.

Recursive merge sort commonly merges into a temp buffer then copies back — **two** writes per element per level. A **ping-pong** implementation merges from buffer A into B, swaps roles next level, and (with correct parity) finishes in the desired buffer, making one read + one write per element per level. This simple change reduces memory traffic significantly.

### 5.4 Sorting networks

A **sorting network** is a fixed sequence of compare-exchange operations (comparators) independent of data. Examples:

- **Batcher's odd-even mergesort** and **bitonic sort** give networks of size `O(n log² n)` (bitonic) or slightly better with odd-even merge.
- For small sizes (8, 16, 32, 64, 128, 256), networks are ideal for SIMD: the same comparator pattern can be applied across vector lanes or across multiple independent blocks in parallel, and there are no branches.

Our merge implementation uses:

- Batcher network sort16 for base runs (16 elements),
- bitonic merge networks for widths 16/32/64/128/256 built from min/max and lane-permutation primitives,
- branchless streaming merge for larger widths.

Sorting networks are data-independent — a double-edged sword: no branch misprediction, but you always perform all comparators even on nearly sorted data.

### 5.5 Parallel work/depth of our two sorts

- **Chunked bubble:** split into `T` chunks. Each chunk of size `n/T` does `Θ((n/T)²)` work; total `Θ(n²/T)`; for fixed `T` still `Θ(n²)`. Depth (span) per chunk `Θ(n/T)` phases, parallel wall clock `~n/T` phases. At `n=1M`, `T=5`, chunk=200k: phase count ~200k, each phase processing ~100k pair comparisons per thread (vectorized/parallelized inside).
- **Merge sort:** chunk sort work `Θ(n log(n/T))`, merge tree work `Θ(n log T)`, total `Θ(n log n)`. Depth `Θ(log n · merge-span)` with split merges parallelized.

### Lesson 5 — Key takeaways
- Asymptotics bound what constant-factor work can achieve; always know your `n` and complexity class.
- Odd-even transposition is the parallel-friendly form of bubble sort; fixed `n` phases suffice, enabling branchless/vectorized kernels.
- Ping-pong buffers and cache tiling are standard merge-sort engineering.
- Sorting networks trade data-independence (no branches) for fixed comparator counts; they vectorize beautifully for small sizes.

### Common traps
- Equating "parallel bubble sort" with "fast sort"; it's still quadratic.
- Trying to skip compare-exchange logic with special-case branches that mispredict on random data.
- Forgetting stability/duplicate semantics (our output checks ensure correctness; equal elements compare `<=` consistently).

### Exercises
1. Prove (or sketch) that odd-even transposition sorts a 0-1 sequence in at most `n` phases.
2. Why does an even-length chunk need `len/2` cycles and an odd-length chunk need `(len+1)/2`? Test your formula on `n=3` and `n=5` by hand.
3. Count comparisons for bottom-up merge sort with an initial run size of 32 on 1M elements; compare with run size 1.

---

## Lesson 6 — Parallel Patterns, Synchronization, and Load Balancing

### 6.1 Threads, scoped lifetimes, and work partitioning

Our parallelization structure:

1. **Data-parallel chunks:** split `n` elements into `T` contiguous chunks (recall contiguous chunks avoid false sharing; strided interleaving would put adjacent threads on the same cache lines).
2. **Fork/join:** chunk sort runs in `T` threads; join; then merge levels.
3. **Dynamic task pool (optimized versions):** workers loop over an atomic task index. This absorbs slight per-core speed differences and OS scheduling jitter. The simple Rust variant instead uses `std::thread::scope` and spawns `T` threads per chunk sort.

Why contiguous chunks? Sequential scans per thread maximize prefetching and spatial locality; each thread owns its chunk's cache lines. In a **chunked bubble**, pair boundaries are confined to one chunk; each chunk is sorted independently and then merged.

### 6.2 Work-pool design and memory ordering

The optimized implementation uses a persistent pool:

- `nworkers = T-1` worker threads plus main.
- Main fills `tasks[0..ntasks]`, stores `ntasks`, resets `next_task`/`completed`, then increments `epoch` with `Release` ordering.
- Workers spin-wait on `epoch` with `Acquire` loads (emitting `yield` inside the spin), then loop fetching `task = next_task.fetch_add(1, Relaxed)` until all tasks are drained. Each worker increments `completed` with `Release` when done.
- Main also drains tasks; after its own work it increments `completed` and spins until `completed == nworkers + 1` (Acquire).

**Memory-model theory:** release/acquire pairs establish happens-before: main's writes to task fields happen-before each worker's reads after observing the new epoch; worker task side effects happen-before main observes `completed`. Without such ordering, the CPU/compiler could reorder task writes past the epoch store or cache reads.

**Race case study:** an earlier pool version reset the task array after main saw a completed count, without an epoch/participant barrier. A lingering worker could wake late, fetch a stale task index or race with the next batch, causing duplicate work or missing work. Rare intermittent mismatches exposed it; the epoch participant-arrival barrier fixed it and ThreadSanitizer + stress tests confirmed.

**False sharing in synchronization:** `epoch`, `next_task`, and `completed` are hot atomics. They are separate fields; in C, barrier flags were padded to 64 bytes per thread to avoid adjacent flags sharing cache lines. High-frequency atomic contention on a shared line can dominate; our bubble loop's barrier version showed ~0.46 µs per barrier at 5 threads, which became negligible once phases were fused/chunks reduced passes.

### 6.3 Merge-path splitting: parallel merging without locks

Merging two sorted arrays `A[a0..a1)` and `B[b0..b1)` in parallel is non-trivial because output positions depend on both inputs. The **merge-path** trick splits the merged output at a rank `left_total`:

Find `x` from `A` and `y = left_total - x` from `B` such that the smallest `left_total` elements are exactly `A[a0..a0+x)` plus `B[b0..b0+y)`. A binary search finds `x` in `O(log lenA)`:

```
low = max(0, left_total - lenB)
high = min(left_total, lenA)
while low < high:
    x = low + (high - low)/2
    y = left_total - x
    if A[a0 + x] < B[b0 + y - 1]: low = x + 1   # x too small
    else:                         high = x
```

Then left output `[out0, out0+left_total)` comes from `A[a0..a0+x), B[b0..b0+y)`, and right output from the remainders. The sub-merges write disjoint output ranges and read disjoint input slices → thread-safe with zero locks. Applying it recursively (1 split = 2-way, 3 splits = 4-way) lets the merge tree keep all `T` threads busy; in the optimized code the split point is also aligned to 4 elements for vector-friendliness.

**Complexity note:** each split costs `O(log n)` binary search but total merge work remains `O(n log n)`; the log overhead is tiny relative to the `O(n)` merge at large sizes and pays off through parallelism and latency hiding.

### 6.4 Latency hiding in merges: interleaving chains

A scalar merge has a dependency chain: each output requires loading `src[i]` and `src[j]`, comparing, selecting, and updating pointers. Load-to-use latency plus pointer update serializes progress. Two remedies:

- **2-way / 4-way split inside a single merge** (our `merge_seq_2w` and 4-way vector loop): independent pointer chains alternate, giving the out-of-order engine multiple loads in flight.
- **8-output vector steps**: process 8 outputs per loop iteration with compare masks and pointer advances; latency of `addv` is hidden by 4 independent chains.

This is a general technique: when a loop is latency-bound, create independent instances of the chain (loop unrolling with independent accumulators, split ranges, multiple streams) rather than merely increasing instruction count.

### 6.5 Load balance and adaptive chunk counts

For merge sort, using exactly `T` runs can underutilize threads during merge levels (a level might have 2 merges, leaving threads idle). Fine-grained chunking (e.g., `k = 8·T`, capped, or adaptive `k=8/16/32` by `n`) gives the dynamic pool enough independent tasks per level. The total comparison work `O(n log n)` stays the same; we trade a few extra merge levels for better parallelism. For bubble sort, chunk count must remain `T` (increasing it would reduce the quadratic work and violate the algorithmic intent).

### 6.6 Asynchronous subtleties: buffer parity and copies

- **Ping-pong parity:** with a merge tree of `levels` depth, if the starting buffer parity is wrong, the final sorted result lands in the scratch buffer and requires an extra `O(n)` copy. The optimized merge sort computes the level parity and writes the final level directly into `a`. Even better, chunk sorting can target the buffer that makes the merge tree land in `a` without a final copy — an agent found and fixed a ~6–17% loss at 100k from that single final copy.
- **Odd leftover runs** in unbalanced merge trees are simply copied to the next buffer (`memcpy`) while pairs are merged; alignment and parity alignment keep vector loads aligned at split points.

### Lesson 6 — Key takeaways
- Contiguous chunks maximize locality; dynamic task pools improve load balancing; scoped threads are cleaner when overhead is negligible.
- Atomics and barriers need a memory-ordering argument: release/acquire, epoch barriers, participant counts.
- Merge-path binary search partitions merge output into disjoint ranges, enabling lock-free parallel merges.
- Independent pointer chains hide load-to-use latency; interleaving is often the real speedup in scalar merges.
- Parities and copies matter: a hidden full-array copy can cost more than the algorithm's merge work at small `n`.

### Common traps
- Assuming `as_slice()`/raw pointer writes are synchronized without atomics/fences.
- Spinning on a non-atomic flag (data race, optimizer may hoist).
- Over-packing atomics/flags on one cache line.
- Spawning threads inside inner loops; or using `thread::scope` per merge level for sub-millisecond kernels without measuring spawn overhead.
- Forgetting the final parity copy or handling odd leftover runs incorrectly.

### Exercises
1. Simulate the epoch barrier protocol with two workers and one main thread. What goes wrong if main resets `next_task` while a worker is still between `fetch_add` and reading `tasks[idx]`?
2. Given two sorted 1M-element halves, compute merge-path split positions for `left_total = n/2` by hand reasoning; why is `A[x] < B[y-1]` the right comparison?
3. Design a parallel merge tree for 5 runs using scoped threads; how would you avoid copying leftover runs? (Hint: triple buffer or parity tracking.)

---

## Lesson 7 — Branchless Code, ILP, and Roofline Analysis

### 7.1 Conditional selects and min/max

On ARM64, `csel` selects between two registers based on flags; `smin`/`smax` compute vector min/max. LLVM/GCC choose these for branchless ternaries. Sometimes the compiler can generate branches where you expect selects: check assembly if it matters.

Our branchless compare-exchange:

- Scalar: `int swap = x > y; a[i] = swap ? y : x; a[i+1] = swap ? x : y;`
- Vector NEON: `mn = vminq(a, b); mx = vmaxq(a, b)` applied to lanes.

Subtle cost: branchless unconditional stores write both elements even when no swap is needed, dirtying cache lines; branchy code stores only on swaps. On random data the branch misprediction penalty dominates the extra store traffic; on nearly sorted data a branchy/early-exit version could win. Always consider the distribution.

### 7.2 Data-dependent loops and early exit

Odd-even transposition always runs the worst-case pass count in the final kernel. Early termination would require tracking whether a cycle swapped, adding vector compare/OR/reduce work inside the hot loop plus periodic synchronization. Measurement showed the savings are ~0.2–0.4% of phases on random data (min phases ≈ 0.996–0.998 of `n`), while the tracking costs more than it saves — so tracking was dropped.

In a different workload (already sorted, or mostly sorted arrays), an early exit check could be a huge win, and the optimal choice reverses. This illustrates **distribution-aware engineering**.

### 7.3 Roofline analysis of the bubble kernel

The roofline model plots achievable performance vs arithmetic intensity, bounded by memory bandwidth and peak compute. For our ARM64 NEON core:

- Vector ALU ops (min/max) issue peak measured/estimated ~13–17 G ops/s (each op handles 4 int32 lanes).
- The P=8/BBK=2 kernel executes per 32-element-two-cycle block step:
  - 32 `vmin`/`vmax` instructions,
  - 4 `vext` shuffle instructions (which share the vector issue pipeline),
  - load/store instructions for 8 vectors (two per stream? 8 loads of stream vectors per block, 8 stores when output).
- Per scalar compare-exchange, that's 0.5 vector min/max instructions theoretically minimal (4 lanes each).
- Measured throughput ~13.7–15.8 G min/max/s ≈ 97% of vector issue peak.

What remains? Removing a shuffle (`vext`) per cycle via more streams/layouts was tried (P=4/4, 6/3, 8/1, 10/2, 12/2, 16/1, etc.) and either added shifts or spilled registers; microbenchmark variants (L1 cache blocking with halo and ping-pong buffers, unaligned-load/store kernels, hand-written asm rewrites, aligned-store representations) were slower. That is what "at the roofline" means in practice: further gains require changing the algorithm or violating constraints, not tweaking the same loop.

### Lesson 7 — Key takeaways
- Prefer conditional selects/min-max over 50/50 branches on random data.
- Don't unroll/bloat blindly; watch spills and issue saturation.
- Early exit profitability depends on data distribution; measure it.
- Roofline tells you which optimization class can still help and when to stop.

### Common traps
- Using branchless code on sorted data where branches are perfectly predictable (could be slower due extra work).
- Treating compiler flags as a substitute for understanding codegen.
- Chasing instruction counts without checking dependency or memory stalls.

### Exercises
1. Write a branchless `min`/`max` compare-exchange in C and inspect the AArch64 assembly for `csel`/`smin`/`smax`.
2. Estimate bubble runtime at `n=1M`, 5 threads, if every chunk kernel ran at exactly 15 G min/max ops/s. Compare with observed ~1.0–1.4 s (load-dependent).
3. Design an experiment to determine whether a loop is ALU-issue-bound or load/store-bound (hint: keep data in L1 vs stream arrays; vary one operation; check instruction counts).

---

# Part III — SIMD, Kernels, and Compiler Craft

## Lesson 8 — SIMD and ARM64 NEON Programming

### 8.1 The NEON model

NEON is ARM's 128-bit SIMD: each vector register holds 4 × `int32` lanes (or other lane shapes). Three ingestion paths:

1. **Compiler auto-vectorization** (GCC/LLVM): can generate `ld2`/`st2` or shuffles. In our early C code, GCC auto-vectorized the odd-even stride-2 loop using `ld2`/`st2` (de-interleaving even/odd elements into two vectors), giving a 5× speedup vs scalar branchy. Not all loops vectorize: alias checks, unknown strides, reductions, and control flow can block it.
2. **Intrinsics** (`arm_neon.h` in C, `std::arch::aarch64::*` in Rust): explicit control, same instruction set. Our final kernels and merge networks use intrinsics for predictable codegen.
3. **Hand-written assembly**: considered (and one agent hand-tuned a BK=2 loop); performance was equal to the compiler because both were ALU-issue-bound. Assembly is the last resort for rare instruction-level tricks, not a magic speedup.

### 8.2 Core NEON primitives used in the course

| Intrinsic | Meaning | Use in our code |
|---|---|---|
| `vld1q_s32` / `vst1q_s32` | load/store 4×i32 | vector loads/stores |
| `vminq_s32`, `vmaxq_s32` | lane-wise min/max | branchless compare-exchanges |
| `vrev64q_s32` | reverse lanes within each 64-bit half | pair swaps, bitonic steps |
| `vextq_s32::<N>(a,b)` | extract 4 lanes from concatenation `a||b` shifted by N lanes | lane shifts across boundaries, carries |
| `zip1/zip2`, `uzp1/uzp2`, `trn1/trn2` | interleave/deinterleave/transpose | 4×4 transposes, bitonic shuffles |
| `vqtbl1q_u8`, `vqtbl2q_u8` | byte-wise table lookup (16B from 1 or 2 source vectors) | arbitrary lane permutation macros (e.g., bitonic merge pair) |
| `vcgeq_s32`, `vaddq_u32`, `vaddvq_s32` | vector compare → all-ones mask; add; horizontal add | count how many elements taken from one stream in a merge step |
| `vld2q_s32`, `vst2q_s32` | structured load/store de-interleave/interleave even/odd | two-phase bubble streaming (agent 1) |
| `vbslq_s32` | bitwise select using mask | conditional lane merge after min/max |

### 8.3 Layouts: SoA vs AoS vs multi-stream

Vector algorithms require data in suitable lanes. Three layouts matter:

- **SoA (split arrays):** e.g., `E[i] = A[2i]`, `O[i] = A[2i+1]`. Even pairs are `(E[i], O[i])` (aligned lane-wise min/max), odd pairs connect `O[i]` with `E[i+1]` (needs a lane shift `vext`). This is clean and was agent 2's design: one `vext` per cycle per vector plus shift-form `H` to save another; with BK=2 fusion, 1.35–1.42 s at 1M.
- **AoS interleaved:** `ld2` de-interleaves two vectors from contiguous pairs; the fused even+odd streaming pass with `INT32_MAX` sentinels was agent 1's design (2.0 s).
- **P=8 multi-stream AoS blocks:** 8 streams interleaved so that one block of 32 elements holds 4 groups × 8 stream vectors. Within a group, even pairs are lane-wise between stream pairs (no shuffle!); odd pairs mostly lane-wise with only boundary stream `S7`/`S0` needing a `vext`. This amortizes shuffle cost over 8 streams and gave the final ~1.0 s kernel.

The trade: more streams lower shuffle amortization but raise register pressure (32 vector registers). P=8/BBK=2 was the spill-free sweet spot; P=10/12/16 spilled.

### 8.4 Sentinel padding

To vectorize over a chunk without scalar tail branches, round the chunk length up to a multiple of 32 and fill the extra positions with `INT32_MAX`. Because sentinels are the maximum possible signed 32-bit value, compare-exchange min/max can never push them into a lower position than real data; they stay at the tail. Pack/unpack loops touch only `q < len`, so the logical chunk is unaffected. This lets the kernel run a uniform vector loop without any bounds checks, while preserving exact correctness.

For NB: `INT32_MIN` sentinels were tested for a left-halo cache-blocking variant and a correctness issue was caught/fixed; on the right side, max sentinels are safe by monotonicity. Sentinels must match the comparison direction and edge.

### 8.5 Auto-vectorization pitfalls: alias checks and in-place loops

In the Rust port, `sort16_blocks(dst, src)` (sorting 16-element base runs) was auto-vectorized by LLVM, but LLVM inserted a runtime alias check. In the real chunk-sort parity, `dst == src` (in-place), so the check failed and execution fell back to a scalar path — ~26% slowdown in block sorting. C's GCC vectorized the in-place loop without that fallback. Fix: split into `sort16_blocks` (out-of-place) and `sort16_blocks_inplace(p)` (known single pointer), allowing the vectorizer to handle it. This is a prime example of why **performance is compiler- and context-dependent**; a microbenchmark `net_rs` had even been dead-code-eliminated because its output was unused, hiding the issue.

### 8.6 Register pressure, spills, and instruction scheduling

- Every vector you keep live across a block step competes for 32 architectural registers (often fewer available after compiler temporaries). Spills show up as `str qN, [sp, #offset]` / `ldr qN` inside hot loops.
- Software pipelining (loading next block while computing current) hides load latency but increases live state (our kernel keeps `EV[2][8]`, `h0/hp` arrays). Fusing 2 cycles with 8 streams sits at the edge; 3+ spilled.
- Unrolling a huge vector body (our kernel's macro-based 8× outer unroll in C) was beneficial in GCC but made LLVM's Rust version slower due to pressure; it was reverted in Rust, with per-chunk throughput matching anyway. The C kernel is larger (0xea8 bytes) vs Rust rolled (0x1ec bytes) yet similar throughput — instruction scheduling matters more than code size here.

### Lesson 8 — Key takeaways
- Choose a data layout that aligns the bulk of comparisons lane-wise and minimizes shuffles; amortize unavoidable shifts across streams.
- Sentinel padding enables branchless vector loops; choose sentinel values carefully.
- Explicit intrinsics give deterministic codegen; auto-vectorization depends on alias analysis and function context.
- Watch register pressure: more fusion/streams can spill and lose.

### Common traps
- Forgetting that vectorization across loop iterations requires disjoint iterations (or alias proofs).
- Microbenchmarks whose results are dead-code-eliminated (always use a sink/checksum).
- Using a sentinel that can be swapped into real data (e.g., MIN sentinel with ascending sort).
- Assuming NEON is always faster: for some access patterns/dispatch (our early `ld2`/`st2` attempts) scalar branchless code was competitive.

### Exercises
1. Implement `rev4_lanes` (reverse the 4 lanes of an `int32x4_t`) via `vrev64q`+`vextq` and via `vqtbl1q_u8`. Which is fewer instructions? Why did C choose `tbl` while LLVM kept two instructions in Rust? (Hint: compiler cost models and instruction availability.)
2. Why does P=8 AoS need only a shift at stream boundaries? Draw a 32-element block and mark which pairs are compared in each phase.
3. Write a small C/Rust harness to time a vector kernel with an output checksum, and verify via disassembly that the loop is not eliminated.

---

## Lesson 9 — Case Study: Building the Bubble Kernel

This lesson walks the evolution of the bubble sort kernel, linking each step to the theory:

### Step 0 — Naive sequential bubble (baseline)
- `if (a[i] > a[i+1]) swap` → branch mispredictions on random data.
- Stride-1 scan → store-to-load forwarding dependency.
- Whole array one thread.
- 1M result: **939 s**.

### Step 1 — Branchless, parallel odd-even over whole array
- Branchless compare-exchange (cmin/cmax) → ~5× at 100k.
- Odd-even transposition phases → disjoint pairs; two phases per cycle; 5 threads + spin barrier; thread pinning; unrolling.
- 1M: **31.4 s**. Still `5×10¹¹` pair operations; parallel scaling limited by barrier overhead and memory contention.

### Step 2 — Parallel chunking + merge of runs
- Split into `T=5` chunks; each thread runs odd-even transposition on `n/5` elements → total work `n²/(2T)` (still `Θ(n²)`), 5× less.
- Merge sorted runs with parallel merge tree.
- Fixed pass count (`ceil(len/2)` cycles; later `ceil(ceil(len/2)/BK)` passes for BK fused cycles).
- 1M: **~5.2 s**.

### Step 3 — Vectorization experiments
- **Plain fused scalar odd-even with padding**: candidate layout with sentinels; initially slower (1.28 s vs 0.78 s single-thread at 100k) due to serial carry dependency.
- **NEON `ld2`/`st2` fused stream over padded chunk** (agent 1): loads 8 elements de-interleaved, even min/max, odd with `vext`, stores interleaved; tracks swap masks every 64 cycles for early exit. 1M: **~2.02 s**.
- **Split E/O arrays with software-pipelined K-cycle kernel** (agent 2): keeping E in shifted form H saves one shuffle; BK=2 optimal; per-chunk `mmap` scratch crucial for cache/bank behavior. 1M: **~1.35–1.42 s** (merge simultaneously improved).
- **P=8 multi-stream AoS kernel** (agent 11): reorganizes into 8 streams × 4-lane vectors; one `vext` per group boundary amortized over 8 streams; two cycles fused per pass; no spills; unroll8 + code alignment tuning later. 1M: **~1.0 s** (fresh-input verified ~0.96–1.03 s).

### Step 4 — Rejected bubble ideas and why
- Larger fusion K/BBK (3,4,6,8) → register spills, 1.2–2.6× slower.
- More/fewer streams (P=4/6/10/12/16) → worse shuffle amortization or spills.
- Hand-written asm post-index rewrite of BK2 → neutral (already issue-bound).
- Early-exit sortedness checks → random data needs ~99.7% of phases; overhead > gain.
- L1 temporal cache blocking with halo + ping-pong buffers → 2–20% slower (more memory ops/pack overhead).
- Aligned-store representation with extra shift → slower.
- Explicit manual Rust unroll 2/4/8 → slower (LLVM register pressure).
- `-mcpu=apple-m1/m2, cortex-a76, neoverse-n1` sweeps → no gain over `-march=native`.
- THP/`MAP_POPULATE` → slower/neutral.
- Fixed pass count vs periodic early exit → fixed passes slightly won for the final kernel (~0.5–1%).

### Lesson 9 — Key takeaways
- Optimize in layers: algorithm/parallelization, data representation, dependence structure, vectorization, then micro-tuning.
- Most "clever" extensions beyond the sweet spot (K, streams, unroll) lose to spills or dependencies.
- Keep an experiment log of rejected approaches; it prevents loops and documents why the design is at its limit.

### Exercises
1. For a chunk of length 200,000 with P=8 layout and BK=2, compute: groups, blocks `V`, scratch elements, number of passes.
2. Explain why sentinels in the P=8 layout must be written before the first pass and why `INT32_MAX` cannot migrate into valid data.
3. Estimate the kernel's minimum time: 200,000 elements, 2 cycles fused, 32 min/max + 4 vext per 32 elements per 2-cycle step, ~16 G issue/s. Compare with the observed ~0.75–0.8 s single-chunk time (consider only the pair-work term; note thread's clock/issue estimate uncertainties).

---

## Lesson 10 — Case Study: Building the Merge Sort

### Step 0 — Sequential merge sort baseline
- Recursive merge into temp + `memcpy` back each level: two writes per element per level.
- Branchy merge loop: unpredictable on random runs.
- 1M: **60.4 ms**.

### Step 1 — Parallel chunks + ping-pong + branchless merges
- Bottom-up ping-pong levels: one read/write per element per level.
- Using chunking + parallel merge tree, initial improvements brought merge to ~4–15 ms across iterations.
- **Parallel merge-path splits**: each pair's output partitioned into 2 or 4 disjoint ranges via binary search; independent pointer chains interleaved (`merge_seq_2w`, 4-way vector merge).
- **Persistent worker pool**: avoids `pthread_create`/`join` per merge level and absorbs load imbalance; atomic task queue + epoch barrier.
- **Finer chunking**: adaptive `k` (8 for small n, 16/32 for larger) for pool load balance.

### Step 2 — NEON base networks and vector merges
- **Base runs:** Batcher odd-even **sort16** network; initial insertion sort replaced. C auto-SLP-vectorized sort16 across 4 blocks when inlining context allowed; Rust needed explicit in-place/out-of-place split to avoid LLVM's scalar alias fallback.
- **Bitonic merge networks** for widths 16, 32, 64, 128, 256:
  - `sort4_asc`, `bitonic_merge4_asc`, `bitonic_merge4_pair_asc` (final lane permutation fused via `vqtbl2q_u8` table lookups instead of 4 zip/trn shuffles in the optimized C/Rust).
  - `merge16_vec`, `merge32_vec`, `merge64_vec`, `merge128_vec`, `merge256_vec`, `merge_vec_n`; generic vector bitonic merges disabled for widths ≥512 because the streaming merge is faster there.
- **8-wide branchless streaming merge** for large pair merges:
  - Load 4 vectors from each run; compute mins/maxes with reversed B lanes;
  - Emit 8 outputs via paired `bitonic_merge4_pair_asc` and pointer advance computed from comparison masks (`cmge` + lane add + horizontal add): the mask count tells how many A elements were consumed; B advances by the complement; each chain independent across 4-way splits;
  - Remaining tails merged by scalar branchless `merge_range_seq`.
- **Cache tiling 8192** in chunk sort; aligned bounds/split cut points; parity alignment eliminates final copy.
- **Persistent scratch** allocated and touched inside the timed call (timing integrity maintained).
- Result: 1M **~1.2–1.4 ms** across 5 threads (fresh-input median ~1.3 ms).

### Step 3 — What didn't help
- 5–8 stream merges, 16-output steps, alternative bitonic4 shuffle networks: faster in L1-hot microbenchmarks but slower in full cache-cold parallel runs (spills/loads/tails).
- Larger vector bitonic widths (>256): slower than streaming merge.
- 8-way chain splitting: register spills in full workload.
- Hugepages/MAP_POPULATE/pre-touch outside timer: neutral or unfair.
- Pre-touching scratch before timer: apparent 14–20% gain, rejected as timing-integrity violation; inside-timed variant kept.
- Moving thread pool creation before timer was baseline convention; kept consistent.
- Agent 10's retuned constants/alignment and agent 14's BP6/BBK3 variant: below 3% threshold on fresh inputs; not adopted.

### Lesson 10 — Key takeaways
- Ping-pong + cache tiling + sorting networks + streaming vector merge form a layered performance stack; each addresses a different bottleneck.
- Split-based parallel merge keeps O(n log n) work and makes threads independent without locks.
- Buffer parity/alignment can matter more than expected (final-copy elimination).
- Microbenchmark wins don't always survive full cache/parallel conditions; validate in context.

### Exercises
1. Show why ping-pong merge sort with correctly chosen start buffer avoids a final copy. Derive the parity for `k = 5` runs and a 5-thread merge tree.
2. Work out the lane arrangement in `merge16_vec`: given sorted `a[0..8)` and `b[0..8)`, why does reverse-lane `b` plus min/max halves produce a bitonic merge? Sketch for 4 elements.
3. Write a small harness comparing branchy vs branchless merge on random equal-length runs; explain variance across sorted vs random data.

---

## Lesson 11 — Compilers, Toolchains, and Debugging Performance

### 11.1 Compiler flags that mattered

Optimized builds used:

- C: `gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra`
- Rust: `rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort`
  - `codegen-units=1` improves cross-function inlining optimization.
  - `panic=abort` avoids unwinding overhead.
  - `target-cpu=native` enables the native ISA features (NEON is baseline on AArch64; native also tunes scheduling).

Flag experiments that did NOT help or hurt:
- LLVM `--unroll-count=4`, runtime-unroll flags: bigger code, neutral/slower or heavier spills.
- `--align-all-functions=6`: aligned hot functions but did not close the Rust merge gap; the real issue was alias/vectorization and inlining choices.
- `-mcpu=apple-m1/m2`, `cortex-a76`, `neoverse-n1`: no gain over native.
- clang vs gcc comparisons: no clear win in the bubble kernel sweeps.
- `-Ofast` / `-fno-tree-vectorize`: neutral/slower for our integer kernels.

### 11.2 Reading assembly and symbol sizes

Tools used repeatedly:

- `objdump -d binary | awk '/<func>:/,/^$/'` to isolate a function.
- `nm -S --size-sort binary | grep func` to see whether functions were inlined or outlined, and relative code size.
- Counting `smin/smax/vext/tbl/ldp/stp` to verify vectorization and look for spills (`ldr q, [sp]` inside hot loops).
- Comparing compiler output across C and Rust to find codegen differences.

Key findings from disassembly:
- C `rev4_lanes` compiled to one `tbl` while Rust emitted `rev64 + ext` (2 instructions). Replacing Rust's implementation with `vqtbl1q_u8` matched C, though the merge gap turned out to be dominated by the sort16 alias fallback.
- C `merge_seq_to` was ~2.9× larger than Rust's due to GCC's aggressive loop unrolling; Rust heat was actually in sort16, not merge loops.
- Rust `bubble_kernel_p8` is much smaller than C's (rolled vs GCC unroll8) but per-chunk throughput is equal/slightly better — code size ≠ speed.
- Basis for choosing `#[inline(never)]` on Rust hot functions (`merge_seq_to`, `merge64_vec`, `bitonic_merge64_inplace`, `sort16_blocks`) to match C outlining and avoid register-pressure/code-bloat issues.

### 11.3 Safety vs performance in Rust

Rust's default bounds checks can slow loops if not hoisted/eliminated:

- Our optimized Rust uses raw pointers and slices only where needed; `get_unchecked`/pointer arithmetic inside hot kernels and merge loops.
- The clean Rust uses safe slices in the merge and packing loops and still reaches ~same bubble performance; merge sort pays a modest cost (13–16 ms vs C's ~10–13 ms for scalar merge? Actually optimized NEON merge is ~1 ms; clean scalar merge is ~13–16 ms).
- Aliasing and auto-vectorization differ from C: LLVM's runtime alias checks can deoptimize in-place loops; explicit in-place/out-of-place functions (as done for sort16) restore vectorization.
- TLS vs atomics: C's `__thread` threshold variable became an `AtomicUsize` in Rust; measurable but secondary.
- `std::thread::scope` gives safe scoped threads; `Vec` safe allocation replaced `mmap` in the simple version without huge performance damage for bubble chunks (per-chunk allocations are still separate and page-backed by glibc for 800 KB buffers).

### 11.4 Inlining, outlining, and code placement

- GCC chose to outline `merge64_vec` and `bitonic_merge64_inplace`; Rust's `inline(always)` inlined them into `merge_sort_chunk_to`, producing a larger function and different scheduling. Matching C's outline decisions helped Rust merge performance.
- Marking four hot merge functions `aligned(64)` in C compensated for code-address shifts after the bubble kernel grew; in Rust, `align-all-functions` was less effective, highlighting that layout effects are compiler-specific and noisy.
- Outlining `merge_seq_to` (`#[inline(never)]`) matched C; inlining huge functions everywhere can hurt I-cache and register allocation.

### Lesson 11 — Key takeaways
- Inspect generated code; don't guess. `nm` and `objdump` are lightweight, fast analysis tools.
- Understand your compiler's vectorization and alias behavior; shape source to help it (separate in-place/out-of-place, restrict/noalias, outlining).
- Flags are fine-tuning; algorithmic and data-layout choices dominate.
- Rust safety is compatible with high performance if hot spots use controlled unsafe or iterator patterns the optimizer understands.

### Common traps
- Adding `#[inline(always)]` everywhere (code bloat, I-cache misses, compile time).
- Treating compiler flags as portable across GCC/LLVM.
- Assuming Rust `unsafe` automatically matches C performance; LLVM still needs alias/vectorization-friendly code.
- Forgetting that function addresses/layout can change performance by several percent (discovered via aligned(64) experiments).

### Exercises
1. Take a simple C loop and compile with `-O3 -S`; identify vectorization, unrolling, and blocking. Then compile with `-fno-tree-vectorize` and compare runtime.
2. In the Rust port, find `sort16_blocks_inplace`; inspect the generated code for both alias-check branches. Explain why the in-place version is fast now.
3. Compare symbol sizes of `merge_seq_to` in C vs Rust. Which has more instructions? Run both in the block-sort harness and explain why instruction count alone doesn't predict speed.

---

# Part IV — The Campaign, Methodology, and Course Materials

## Lesson 12 — The Full Optimization Campaign and Results

### 12.1 Progression table (1,000,000 int32, 5 threads, ARM64 5-vCPU VM)

Intermediate numbers are from the round where adopted; machine noise varied absolute times by up to ~2×, so ratios/trends matter more than individual digits.

| Version / round | Key technique | 1M bubble | 1M merge |
|---|---|---:|---:|
| Original sequential (`sort.c`) | plain C bubble / merge | 939.360 s | 60.409 ms |
| First parallel (odd-even whole array) | branchless, spin barrier, pinning, unroll | 31.443 s | 15.2–38 ms |
| Chunked parallel bubble | 5 chunks bubble-sorted in parallel + merge tree | 5.24 s | 15–26 ms |
| Agent 1 | NEON fused padded bubble cycle (`ld2`/`st2`/`vext`) | 2.021 s | ~11.3 ms |
| Agent 2 | split E/O layout, BK=2 pipeline, per-chunk mmap; NEON merge networks, split merges, work pool | ~1.35–1.42 s | ~4–5 ms |
| Agent 3 | wider NEON merges, worker pool race fix | ~1.28 s | ~3.0–3.8 ms |
| Agent 4 | finer merge chunking, persistent scratch timed | ~1.18–1.23 s | ~2.3–2.5 ms |
| Agent 5 | NEON 4-way streaming merge, paired bitonic, parity | ~1.20 s | ~1.7–2.2 ms |
| Agent 7 | 8-wide SIMD merge, cache tiling, fixed bubble cycles | ~1.16 s | ~1.37–1.5 ms |
| Agent 8 | parity-aligned chunk output (no final memcpy) | ~1.16 s | ~1.3 ms (100k −16%) |
| Agent 9 | width-specialized loops, Batcher sort16, vqtbl2 | ~1.2 s | fresh 1.31 vs 1.47 ms (~6–11%) |
| Agent 10 | retuned k/alignment/block size | not adopted | not robustly >3% |
| Agent 11 | P=8 multi-stream AoS bubble kernel; aligned merges | −5–15% bubble | −9% at 1M (merge-only) |
| Agent 12 | unroll 8 + aligned(64) hot merge functions | −7–9% bubble | neutral |
| Agent 13 | extensive sweeps | no improvement | no improvement |
| Agent 14 | BP6/BBK3 large-chunk only | ~1.9% median (below threshold) | neutral |
| Final C / Rust port | agent 12 version + Rust parity fixes | ~0.96–1.03 s quiet (fresh) | ~1.2–1.4 ms |
| Clean simple Rust | compact kernel + scalar merge + scoped threads | ~same bubble (within 0–5%) | ~13–16 ms |

Overall: bubble ~930–950× faster than the original sequential program; merge ~45× faster; merge is ~800–1000× faster than bubble at 1M.

### 12.2 Why the bubble work reduction is legitimate and bounded

- Fixed 5 chunks: comparisons = `n²/(2·5)`, asymptotic `Θ(n²)`. In the clean simple variant, bubble is within 0–5% of the optimized one on fresh inputs (single chunk 200k ~750–820 ms across noisy runs; in-process best 1.39–1.53 s vs optimized 1.41–1.45 s for 5 threads).
- Increasing chunks beyond threads was deliberately forbidden; otherwise the "bubble" stage could be reduced toward a merge sort.

### 12.3 Why merge improvements are mostly codegen/parallelism, not asymptotics

- Merge sort stayed `O(n log n)`. Gains came from:
  - halving memory writes per level (ping-pong),
  - branchless comparisons (removing ~50% mispredicts),
  - vector sorting networks for small runs and merge levels,
  - 8-wide streaming vector merge (fewer instructions and pointer updates),
  - merge-path parallel decomposition (all threads busy without locks),
  - persistent pool + dynamic tasks + finer chunking (load balance, no spawn overhead),
  - eliminating final memcpy via parity alignment,
  - cache tiling and alignment.
- The result is ~1 ms for 1M ints on 5 vCPUs; the remaining time is split among memory traffic, task scheduling, and vector issue limits.

### 12.4 The Rust port: what differed from C

- Language doesn't change the ISA: NEON intrinsics map to the same instructions.
- The C source is the reference; Rust porting issues were:
  1. **sort16 in-place alias fallback** (biggest: ~26% of block sort); fixed with separate in-place function.
  2. Outlining hot merge functions to match C codegen/register pressure.
  3. `thread_local!` vs C `__thread` threshold → atomic replacement.
  4. Manual unroll experiments showed LLVM's register pressure behavior differs from GCC; kept rolled kernel.
- Verified parity (in-process harnesses): transfer block sort C 2.220 ms vs Rust 2.232; merge 1M 5-thread C 0.939 vs Rust 0.951 ms; single-thread Rust 3.97 vs C 4.09 ms; 100k merge C 0.089 vs Rust 0.090 ms; per-chunk bubble equal/slightly better.

### 12.5 The clean simple variant: engineering trade-offs

- ~420 lines vs ~1,730 for optimized Rust; same CLI/outputs and full edge correctness.
- Bubble: same P=8 kernel logic, but simplified driver (scoped threads, `Vec` scratch instead of mmap/pool/macro); performance within ~0–5% (overall benchmark still bubble-dominated).
- Merge: deliberately simple scalar branchless bottom-up merge sort; ~13–16 ms at 1M vs ~1 ms optimized. End-to-end runtime remains within a few percent of optimized (since bubble ~1 s dominates); overall benchmark >90% performance.
- Lesson: clean/simple can preserve overall performance when the hotspot is preserved; but per-stage performance on secondary components may be intentionally traded off. Engineering specs should say **which metric** must meet 90% and under what inputs.

### Lesson 12 — Key takeaways
- Track experiments and results with context; numbers without conditions are meaningless.
- Most of the 900× bubble gain is algorithmic work reduction + branchless SIMD + parallel chunking; merge's 45× is mostly memory/write reduction, SIMD networks, and parallel split merging.
- Porting optimized code across compilers/languages often reveals hidden assumptions; validate with microbenchmarks and disassembly.

### Exercises
1. Recompute the speedup factors in the table relative to the original sequential version. Which factor came from chunking, which from SIMD?
2. Explain why the merge sort ratio `bubble/merge` grows from ~15,500× (original) to ~950× at the end? (Careful: it's still huge because bubble is quadratic; the ratio changed mostly because bubble improved more.)
3. Design a 1M-input test suite (seeds, distributions) that would catch a candidate that only works on sorted data or only for even `n`.

---

## Lesson 13 — The Methodology of Optimization

### 13.1 The optimization loop (practical recipe)

1. **Define the contract**: algorithms allowed, asymptotic constraints, correctness (all edge sizes/threads/distributions), timing integrity rules, CLI/output stability.
2. **Baseline and harness**: clean build, representative data generator, timed regions, correctness assertions inside benchmark.
3. **Measure the baseline** under paired, repeated runs; note noise level.
4. **Profile/analyze** the bottleneck with microbenchmarks and disassembly: is it work, branch prediction, dependency, vectorization, memory, synchronization?
5. **Form a hypothesis** for one change, implement on a copy, verify correctness first, then benchmark against baseline on fresh inputs (paired repeats).
6. **Accept only reproducible > threshold improvements**; log rejected ideas with reasons.
7. **Repeat**; after major wins, re-measure roofline to know when to stop.
8. **Independent attempts** (fresh agents/colleagues): they may spot overlooked assumptions (like in-place alias vectorization). Stop when repeated independent attempts find no improvement (plus hard cap if desired).
9. **Re-validate final** with fresh data, all edge cases, and timing-integrity review.

### 13.2 Pitfall catalog (from this project)

- **Fixed dataset bias:** reusing one random file; corrected to fresh inputs per round.
- **Noise as signal:** small apparent wins that vanish in larger fresh-file tests (agents 10, 14).
- **Timing-integrity drift:** pre-touched scratch outside timer in one candidate; strictly disallowed/reverted.
- **Complexity loophole:** increasing chunk counts in "bubble" to shift work into merge; disallowed; chunk count fixed to threads.
- **Microbenchmark distortion:** dead-code elimination (unused sort16 output in a Rust probe made it appear magically fast); L1-hot vs full-cache mismatch (5–8-stream merges faster in isolation, slower in real use).
- **Concurrency races:** pool epoch reset bug; found via intermittent mismatch; fixed with participant barrier; TSan.
- **Compiler version/layout sensitivity:** alignment changes shifting code; Rust alias fallback.
- **Workarounds that move cost:** huge pages/pre-faulting sometimes just move page-fault work; measure complete timed region.
- **API/credit failures in autonomous loop:** salvage intermediate work files; instruct agents to write durable reports.

### 13.3 Checklist for reviewing a performance claim

- [ ] Is the timed region identical in baseline and candidate?
- [ ] Are all required allocations/setup inside the timer (or identically outside)?
- [ ] Are inputs fresh/representative and identical for both?
- [ ] Are there enough paired repetitions? What are median/min/p25 ratios?
- [ ] Is correctness verified on edge sizes, duplicates, extremes, all thread counts?
- [ ] Is the complexity class preserved? Does chunking/algorithm change violate the intent?
- [ ] Are improvements reproducible across multiple fresh files and quiet/noisy conditions?
- [ ] Is the benchmark stable when rerun on another machine / cgroup limit?
- [ ] If concurrency changed, were memory ordering and races audited?

### Lesson 13 — Key takeaways
- Good optimization is experimental science: hypothesis, controlled A/B, fresh data, verification, logging.
- Performance claims need a contract and an audit trail.
- The end of optimization is when you hit a roofline and repeated independent attempts fail; document it.

### Exercises
1. Invent a benchmark cheat that moves work outside the timed region. How would you detect it in review?
2. A candidate improves merge by 4% and bubble by 0.2% on one fresh file, but 1% merge on five others. Do you accept it? What statistical test/repetition strategy would you use?
3. Reconstruct the fastest and slowest runtimes you've seen in this session and discuss how to estimate effect sizes under that variance.

---

## Lesson 14 — Labs, Quiz, Glossary, and Reading

### 14.1 Lab sequence (do these on the repo)

**Lab 1 — Baseline and measurement.** Build `sort.c` and `run.sh`; generate a 1M input. Time the sequential version on smaller `n` (100k is enough to avoid 15 minutes) and verify bubble vs merge complexity scaling. Write a tiny benchmark script reporting min/median.

**Lab 2 — Branchless + ILP.** Replace the branchy swap with branchless min/max; compile with `-O3 -march=native`; compare runtime; inspect assembly for `csel`. Then implement stride-2 odd-even phases vs stride-1 bubble passes in a microbenchmark; measure the store-to-load dependency effect.

**Lab 3 — Parallel chunks.** Add `std::thread::scope` (Rust) or pthreads (C) to sort 5 chunks in parallel; merge runs with a simple branchless merge. Measure scaling 1→5 threads and verify work reduction `n²/(2T)`.

**Lab 4 — SIMD.** Write a NEON/auto-vectorized compare-exchange loop; try `ld2`/`st2` or split even/odd arrays. Use sentinel padding to remove tails. Inspect vector instruction counts and measure against scalar.

**Lab 5 — Cache and allocator effects.** Compare a single contiguous scratch buffer across threads vs per-thread separate allocations for the bubble kernel; observe the effect (this reproduces the ~2× cache-set/bank story). Try cache tiling in merge sort.

**Lab 6 — Parallel merge.** Implement parallel merge-path splitting of a merge into 4 disjoint output ranges; verify results and measure against sequential merge. Implement a simple persistent pool with atomic task queue and epoch barrier; test with stress runs and optionally TSan.

**Lab 7 — Disassembly diagnosis.** Given a function that "should" be vectorized, use `objdump` to find why it isn't (alias check, spills, scalar tail). Fix the Rust sort16 alias-fallback issue yourself in a copy.

**Lab 8 — Rust parity.** Port a small kernel from C to Rust intrinsics; benchmark with in-process harnesses; explain any gap via compiler output.

**Lab 9 — Build the clean variant.** Strip the optimized implementation to a simple one while choosing what to keep (e.g., keep the hot kernel; simplify merging). Measure and report per-stage vs overall performance trade-offs.

**Lab 10 — Honest evaluation.** Design and run a fresh-input paired benchmark for two implementations under current machine noise; compute medians/paired ratios; decide adoption with a pre-declared threshold.

### 14.2 Quiz (answers/hints below)

1. Why does `if (a[i] > a[i+1]) swap` cost more than branchless min/max on random data?
2. In odd-even transposition, why can all pairs in one phase run in parallel? What is the worst-case phase count?
3. What does `INT32_MAX` padding do in the bubble kernel? Why must sentinels be larger than all data?
4. Explain the difference between latency and throughput; give one example from the project where fixing latency (not instruction count) helped.
5. Why did per-chunk `mmap` improve the 5-thread bubble kernel relative to one contiguous scratch allocation?
6. What memory-ordering guarantee does the pool's epoch barrier provide? What race does it prevent?
7. How does merge-path binary search let two threads merge without locks?
8. Why is ping-pong merge sort faster than merge + copy-back?
9. What is the 0-1 principle and how does it justify sorting networks?
10. Why might LLVM not vectorize an in-place sort16 loop while GCC does? How was it fixed?
11. Why is total benchmark runtime still ≥90% of optimized in the clean Rust version even though its merge sort is ~10× slower?
12. Name three benchmark pitfalls from the project and how each was mitigated.

**Answers/hints.** 1: ~50% misprediction; pipeline flush 10–25 cycles; branchless uses conditional selects (or SIMD min/max). 2: Disjoint index pairs; ≤ n phases (= n/2 even+odd cycles). 3: Sentinel never swapped into the real prefix because min/max never moves max earlier; allows full-block vector loop without tail handling; MIN would not be safe for ascending data. 4: Latency=delay of one operation, throughput=rate; interleaving 2-way/4-way merge chains hid load-to-use latency and sped up merges. 5: Avoids cache set/bank conflicts from synchronized same-stride addresses across threads; separate page-rounded mappings change address mapping and reduce contention. 6: Release/acquire happens-before task publication and completion; prevents stale task reads/reset races between batches. 7: Split output at a rank found by binary search so each half uses disjoint input/output ranges. 8: Ping-pong reads/writes each element once per level; copy-back writes twice. 9: A comparator network sorts all inputs iff it sorts all 0-1 inputs; bitonic/odd-even networks are proven via this; enables fixed branchless vector schedules. 10: Runtime alias check fails when `dst==src`; split into dedicated in-place and out-of-place functions. 11: Bubble dominates ~99.9% of runtime; merge extra ~12 ms on ~1 s is ~1%; per-stage merge performance is traded for simplicity. 12: Fixed dataset→fresh random files per round; timing-integrity→all setup inside timer for both; microbenchmark dead-code/L1 distortion→sink checksums, full workload verification, in-process harnesses.

### 14.3 Glossary

- **ALU**: arithmetic/logic unit; also vector ALU pipelines handling SIMD.
- **Amdahl's law**: serial-fraction bound on speedup.
- **AoS / SoA**: array-of-structures vs structure-of-arrays data layout.
- **Branch misprediction**: penalty when speculative branch direction is wrong; pipeline flush.
- **Cache line**: transfer unit between memory levels (typically 64 B).
- **CPI / IPC**: cycles per instruction / instructions per cycle.
- **False sharing**: threads writing different data on the same cache line, causing coherence traffic.
- **ILP**: instruction-level parallelism; independent instructions overlapped by out-of-order core.
- **Load-to-use latency**: delay from load issue to data available for dependent instructions.
- **Mmap / page fault**: anonymous mapping; first-touch zero-page fault costs.
- **Merge-path split**: rank-based partition of two sorted inputs into disjoint output ranges.
- **NEON**: ARM Advanced SIMD, 128-bit vectors (4×i32).
- **Odd-even transposition**: parallel bubble-sort variant alternating disjoint pair phases.
- **Ping-pong buffer**: alternate two buffers between levels to avoid copies.
- **Release/acquire**: memory-ordering pair establishing happens-before via atomics.
- **Roofline model**: performance bound by max of compute issue and memory bandwidth.
- **Sentinel padding**: inert max/min values at tails enabling branchless vector loops.
- **SIMD / SLP**: single instruction multiple data / superword-level parallelism (vectorizing straight-line code).
- **Software pipelining**: overlap multiple loop iterations/loads to hide latency.
- **Sorting network**: fixed comparator sequence sorting all inputs (0-1 principle).
- **Span (depth)**: longest dependency chain of a parallel computation.
- **Store-to-load forwarding**: forwarding a just-stored value to a subsequent load; latency + dependency risks.
- **Thread pool**: persistent worker threads consuming tasks; avoids repeated creation overhead.
- **Timing integrity**: timed region includes the same required work in baseline and candidate.
- **TLB**: translation lookaside buffer for virtual→physical pages; huge pages reduce misses.
- **Work**: total operations across all processors.

### 14.4 Further reading

- John L. Hennessy & David A. Patterson, *Computer Architecture: A Quantitative Approach* — pipelines, memory hierarchy, ILP, multicore.
- Ulrich Drepper, *What Every Programmer Should Know About Memory* — cache hierarchy, NUMA, allocator/memory details.
- Agner Fog, *Optimizing software in C++* / instruction tables — microarchitecture, branchless code, vectorization.
- ARM Architecture Reference Manual / Arm Neon Programmer's Guide — NEON intrinsics, instruction semantics.
- Intel/ARM optimization manuals for instruction latencies and port mappings (adapt principles to ARM64).
- Gene M. Amdahl, “Validity of the single processor approach to achieving large scale computing capabilities” (1967).
- Kenneth E. Batcher, “Sorting Networks and Their Applications” (1968).
- Michael D. Lam, et al., “The Roofline Model: A Practical Guide for Program Performance Evaluation” (2009).
- Donald Knuth, *The Art of Computer Programming, Vol. 3: Sorting and Searching* — sorting theory and networks.
- Mara Bos, *Rust Atomics and Locks* — memory ordering and concurrent data structures.
- Rust `std::arch::aarch64` intrinsics documentation and `std::thread::scope` docs.
- GCC/LLVM optimization flag and loop-vectorizer documentation.

### Closing note

The deepest lesson of this project is that optimization is layered and empirical: a 5× branchless win, a 5× chunk-work reduction, a 4× SIMD width gain, a ~2× layout/cache win, and micro-level compiler fixes compound only when each is measured against a clean baseline and matched to the actual bottleneck. When both kernels saturate their hardware issue limits and independent attempts fail to find improvements, the right next step is not another flag — it is to document the roofline, verify correctness, and choose the right trade-off (maximal speed vs clean maintainable code) for the job.
