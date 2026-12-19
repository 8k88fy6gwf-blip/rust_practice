# Performance Engineering on Modern CPUs
## A Hands-On Course in CPU, Software, and Hardware Optimization

> **The story.** A sequential C program bubble-sorts 1,000,000 integers in **939 seconds** and merge-sorts them in **60 milliseconds**. Over fourteen rounds of analysis, measurement, and independent optimization attempts, bubble sort drops to about **1 second** and merge sort to about **1.3 milliseconds** — while bubble stays Θ(n²) and merge stays Θ(n log n). The optimized program is then ported to Rust at the same speed, and a separate **418-line clean Rust version** keeps almost all of the end-to-end performance.
>
> This document is the course that explains *why* each optimization works, how to discover it yourself, and how to prove it really worked.

**Companion documents:** [README.md](README.md) (quickstart, syllabus, repo map) · [JOURNEY.md](JOURNEY.md) (the same work told chronologically as a story: wall → theory → attempt → result → next wall) · [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) (Rust language deep-dive) · [C_TECHNIQUES.md](C_TECHNIQUES.md) (C language deep-dive).

---

## How to read this course

- Each lesson follows a simple arc: **question → theory → code → measurement → reflection**. Keep the lab files open: `generate.py`, `sort.c`, `sort_parallel.c`, `sort_parallel.rs`, `sort_parallel_simple.rs`.
- Icons: 🎯 **Objectives** · 💡 **Key idea** · 🧪 **Experiment** · ⚠️ **Common trap** · ✅ **Checkpoint**.
- **Want the chronological story instead of topic-by-topic theory?** Read [JOURNEY.md](JOURNEY.md) alongside this course; each chapter of the journey links back to the relevant lessons here for deeper theory.
- **Numbers are conditional.** All timings come from a shared 5-vCPU ARM64 Linux VM (GCC 15.2, Rust 1.102, Python 3.14) and fluctuated heavily with other workloads. Focus on *ratios and reasoning*, not the last digit. Lesson 4 teaches how to measure anyway.
- Everything here is backed by the files in this repository. When you see a function name, grep for it.

### Table of contents

- [Lesson 0 — Orientation: meet the programs](#lesson-0--orientation-meet-the-programs)
- **Part I — Foundations**
  - [Lesson 1 — What does "fast" mean?](#lesson-1--what-does-fast-mean)
  - [Lesson 2 — The CPU under the hood](#lesson-2--the-cpu-under-the-hood)
  - [Lesson 3 — The memory hierarchy](#lesson-3--the-memory-hierarchy)
  - [Lesson 4 — Measuring honestly](#lesson-4--measuring-honestly)
  - [Lesson 5 — Profiling and hardware counters](#lesson-5--profiling-and-hardware-counters)
- **Part II — Algorithms and parallel thinking**
  - [Lesson 6 — Sorting theory you need for kernel work](#lesson-6--sorting-theory-you-need-for-kernel-work)
  - [Lesson 7 — Parallel patterns and synchronization](#lesson-7--parallel-patterns-and-synchronization)
  - [Lesson 8 — Branchless code, ILP, and roofline analysis](#lesson-8--branchless-code-ilp-and-roofline-analysis)
- **Part III — SIMD and kernel engineering**
  - [Lesson 9 — SIMD and data layouts on ARM64 NEON](#lesson-9--simd-and-data-layouts-on-arm64-neon)
  - [Lesson 10 — Case study: building the bubble kernel](#lesson-10--case-study-building-the-bubble-kernel)
  - [Lesson 11 — Case study: building the merge sort](#lesson-11--case-study-building-the-merge-sort)
  - [Lesson 12 — Compilers, disassembly, and codegen craft](#lesson-12--compilers-disassembly-and-codegen-craft)
- **Part IV — Engineering and capstone**
  - [Lesson 13 — Cross-architecture and portability](#lesson-13--cross-architecture-and-portability)
  - [Lesson 14 — Robustness, safety, and undefined behavior](#lesson-14--robustness-safety-and-undefined-behavior)
  - [Lesson 15 — The full campaign, results, and what remains](#lesson-15--the-full-campaign-results-and-what-remains)
- **Part V — Course materials**
  - [Labs](#part-v--labs)
  - [Lab answer keys and hints](#lab-answer-keys-and-hints)
  - [Quiz and answers](#quiz-and-answers)
  - [Cheat sheet](#cheat-sheet)
  - [Glossary](#glossary)
  - [Further reading](#further-reading)

---

## Lesson 0 — Orientation: meet the programs

🎯 **Objectives:** map every file and function in the lab; understand the two algorithms' dataflow; run all implementations and read their output.

### 0.1 The two pipelines

**Merge sort path** (optimized C/Rust):

```text
main
 ├─ read_file(path) → original Vec<i32>
 ├─ merge_copy = original.clone()          bubble_copy = original.clone()
 ├─ (create persistent worker pool before timer — baseline convention)
 ├─ t0 = now(); merge_sort_parallel(merge_copy, n, threads); t_merge
 │     ├─ merge_prepare(n)                 ← persistent scratch buffer
 │     ├─ choose k runs (adaptive: 8 / 16 / 32 for small / medium / large n)
 │     ├─ pool_submit: type-2 tasks → merge_sort_chunk_to per chunk
 │     │       └─ merge_sort_block_to: sort16 network + NEON bitonic merges + merge_seq_to
 │     ├─ merge_runs_pooled_from: levels of pairwise merges
 │     │       ├─ merge_path_find splits pair output into 2/4 independent ranges
 │     │       └─ pool tasks run merge_seq_to (4-way vector streaming merge)
 │     └─ parity ensures last level writes into `a` (no final full copy)
 ├─ check sorted & print
 ├─ t0 = now(); bubble_sort_parallel(bubble_copy, n, threads); t_bubble
 │     ├─ per-chunk mmap scratch (64B aligned, page rounded)
 │     ├─ pool tasks (type 3): bubble_sort_p8_chunk
 │     │       ├─ pack chunk into P=8 stream-block layout + INT32_MAX padding
 │     │       ├─ bubble_kernel_p8: NEON, 2 fused odd-even cycles per pass
 │     │       └─ unpack back to natural order
 │     └─ merge_sorted_runs_parallel: merge the 5 sorted chunks
 └─ compare outputs, summary, shutdown
```

**Bubble path core idea:** five chunks are sorted independently (total work `n²/(2·5)`, still Θ(n²)), then merged. Everything else is making the per-chunk odd-even transposition kernel run at the NEON instruction-issue limit.

### 0.2 Source map

| Concept | C (`sort_parallel.c`) | Optimized Rust (`sort_parallel.rs`) | Clean Rust (`sort_parallel_simple.rs`) |
|---|---|---|---|
| CPU affinity / environment | `init_cpu_list`, `set_self_affinity_slot`, `reset_self_affinity` | same functions via `extern "C"` FFI | omitted |
| NEON P=8 bubble kernel | `bubble_kernel_p8` (macro `DO_STEP`) | `bubble_kernel_p8` (macro `do_step!`) | `bubble_step` + `bubble_kernel` (plain functions) |
| Chunk pack/unpack & scratch | `bubble_sort_p8_chunk`, `mmap` in `bubble_sort_parallel` | same, via FFI `mmap` | `bubble_chunk`, `Vec` scratch |
| Persistent worker pool | `pool_ensure`, `pool_submit`, `pool_worker`, `pool_drain` | same with `Atomic*`/`UnsafeCell` | replaced by `std::thread::scope` |
| Merge-path splitting | `merge_path_find`, `merge_seq_2w`, `merge_seq_to` | same functions (raw pointers) | not needed |
| NEON merge networks | `sort16_network_to`, `merge16..256_vec`, `bitonic_merge64_inplace`, `bitonic_merge_n_inplace` | same intrinsics | replaced by scalar merge |
| 8-wide streaming vector merge | `MERGE_STEP` inside `merge_seq_to` | `merge_step!` macro | replaced by `merge_into` (branchless pointer loop) |
| Chunk sort / tiling | `merge_sort_block_to`, `merge_sort_chunk_to` | same; `sort16_blocks_inplace` added | `merge_sort_slice` (safe, insertion base 32) |
| Parallel merge tree | `merge_runs_pooled_from`, `merge_sorted_runs_parallel` | same | `merge_all_runs` (sequential levels) |
| Parallel driver API | `merge_sort_parallel`, `bubble_sort_parallel` | safe `&mut [i32]` wrappers internally raw | safe slice functions |
| Report/CLI | `main`, `read_file`, `is_sorted` | same output format, `Instant` timing | same CLI/output |

Dedicated language guides: [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) and [C_TECHNIQUES.md](C_TECHNIQUES.md).

### 0.3 First contact: run the program

```bash
python3 generate.py -n 1000000 -o numbers.bin
./run_parallel_rs.sh 1000000 5      # optimized Rust
./run_parallel_simple_rs.sh 1000000 5
```

The output reports merge sort time, bubble sort time, sorted status, whether the two outputs match, and their ratio. The program exits non-zero if anything is wrong.

✅ **Checkpoint:** Which function produces the actual pairwise compare-exchange in the bubble kernel? Where is `INT32_MAX` used and why is it safe? What is the purpose of `merge_path_find`? (Answers are in Lessons 9–11 and 7.)

---

# Part I — Foundations

## Lesson 1 — What does "fast" mean?

🎯 **Objectives:** separate latency, throughput, work, and span; read a complexity contract; apply Amdahl's law; explain why chunking bubble sort is legitimate but increasing chunk count indefinitely is not.

### 1.1 Four metrics, four different questions

| Metric | Question it answers | Our example |
|---|---|---|
| Latency | How long does one operation take? | merge sort 1M: ~1.3 ms |
| Throughput | How much work per second? | bubble kernel: ~13–17 G vector min/max ops/s |
| Work | How many total operations across all workers? | bubble 1M: ~`n²/2 = 5×10¹¹` pair compares before chunking |
| Span | Longest dependency chain with unlimited workers? | bubble: ~`n` phases; merge level: merge latency of one run pair |

Useful model:

```text
T ≈ max( work / issue_rate , bytes_moved / bandwidth , span_latency , sync_overhead )
```

Every technique in this course attacks one term: fewer operations (chunking, better merge), higher issue rate (SIMD, branchless, ILP), lower traffic (fusion, tiling, ping-pong), shorter span (pipelining, interleaved merge chains), less sync (persistent pool, merge-path splits).

### 1.2 The complexity contract

Earlier lessons in this project came with a rule: bubble must remain Θ(n²), merge Θ(n log n). Splitting into a fixed `k` chunks and bubble-sorting each gives:

```text
comparisons = k * (n/k)² / 2 = n² / (2k) = Θ(n²)   for fixed k
```

With `k = 5` (one chunk per thread), we reduce work 5× while staying quadratic. Letting `k` grow with `n` (e.g., `k = n/1000`) turns the "bubble" stage into `O(n)` plus a merge tree — quietly replacing the algorithm. Even an arbitrarily large fixed `k` makes the "bubble sort" practically dead code. This is a lesson in evaluation: **complexity claims depend on which parameters are fixed and what counts as the algorithm.**

💡 **Key idea:** always state the algorithm, the fixed parameters, and the metric before declaring an improvement.

### 1.3 Amdahl's law and scaling intuition

With serial fraction `s`, speedup on `P` processors is bounded by:

```text
Speedup(P) ≤ 1 / ( s + (1-s)/P )
```

Even `s = 0.10` caps speedup at 10×. In practice, our merge sort has serial costs (task publication, barrier spin, final checks) and shared-memory bandwidth limits; measuring scaling means measuring both wall time and serial overhead, not just dividing by threads.

### 1.4 A first cost estimate

For 1M elements split into 5 chunks of 200k, bubble runs `ceil(200k/2)` even+odd cycles. Each cycle processes ~200k pair comparisons. In the P=8 kernel, 32 vector min/max instructions cover a 32-element block over 2 cycles (i.e., 0.5 vector instructions per compare per cycle pair), plus shifts. At ~15 G vector ops/s, the rough single-thread compute time is seconds-scale; five threads cut it, leaving ~1 s wall clock. Notice we did not need exact cycles to know the order of magnitude or that SIMD + chunking are the big levers.

✅ **Checkpoint:** If chunk count `T` doubles from 5 to 10 with fixed algorithm rules, what happens to total comparisons and asymptotic class? Why did we forbid it?

⚠️ **Common trap:** optimizing the wrong stage because you looked at percentages without knowing total times. At the end, merge is ~1 ms while bubble is ~1000 ms; a 10× merge improvement changes total runtime by ~0.1%.

---

## Lesson 2 — The CPU under the hood

🎯 **Objectives:** explain how superscalar out-of-order execution changes loop cost; identify dependency chains and store-to-load forwarding hazards; explain branch misprediction and why branchless code wins on random data; understand issue-width/roofline limits.

### 2.1 The pipeline picture

```text
 instruction stream
       │
       ▼
┌───────────┐   ┌───────────┐   ┌───────────┐   ┌─────────────────────────┐
│  fetch    │──►│  decode   │──►│  rename   │──►│ out-of-order scheduler  │
└───────────┘   └───────────┘   └───────────┘   │  (waits on operands,    │
                                                │   issues multiple ops)  │
                                                └───────┬─────────┬───────┘
                                                        ▼         ▼
                                                ┌──────────┐ ┌──────────┐
                                                │ ALU 0..k │ │ load/store│ ...
                                                └──────────┘ └──────────┘
```

A modern ARM64 core issues several instructions per cycle and executes instructions out of order as soon as their operands are ready. Performance depends on having enough **independent** instructions in flight to cover latencies:

- ALU ops: ~1–4 cycle latency, multiple per cycle;
- loads: several cycles to L1, tens to main memory;
- vector ops: 4 lanes at a time, similar issue-width constraints.

### 2.2 Data dependencies are the real loop limit

```c
/* stride-1 bubble pass */
for (size_t i = 0; i < n - 1; i++)
    if (a[i] > a[i+1]) swap(&a[i], &a[i+1]);
```

Iteration `i` writes `a[i+1]`; iteration `i+1` reads `a[i+1]`. Store-to-load forwarding lets it proceed, but each iteration waits on the previous store's data (~4–5 cycles), serializing the loop.

Odd-even transposition alternates **disjoint** pairs:

```text
Even phase:  [0,1] [2,3] [4,5] [6,7] ...
Odd phase:      [1,2] [3,4] [5,6] ...
```

Each phase's pairs do not overlap, so iterations are independent: the CPU overlaps them, and SIMD can process several pairs per instruction. This one structural change was ~3.5× faster per comparison than stride-1 bubble.

### 2.3 Branches, speculation, and branchless code

Random compare results are ~50/50 unpredictable:

```text
                  branch predicted
                       │
        ┌──────────────┴──────────────┐
        ▼                             ▼
   continue straight           flush pipeline,
   speculatively               restart at other path
                                  (~10–25 cycles lost)
```

On 100k elements, replacing the conditional swap with branchless min/max:

```c
int swapped = x > y;
a[i]     = swapped ? y : x;
a[i + 1] = swapped ? x : y;
```

reduced single-thread bubble time from ~4.08 s to ~0.78 s (~5×). It also makes vectorization possible: NEON `smin/smax` performs four branchless compare-exchanges per instruction.

⚠️ **Trap:** branchless always stores both elements even when unchanged, increasing store traffic. On random data, avoiding mispredictions wins; on nearly sorted data, a predictable branch may be faster. Always consider the distribution.

### 2.4 Instruction mix and the issue limit

Our final bubble kernel's inner step (one 32-element block over two fused odd-even cycles) contains roughly:

- 32 `vmin/vmax` vector ALU ops (4 lanes each),
- 4 `vext` shuffle ops,
- vector loads and stores (8 stream vectors in, 8 out).

Since a scalar compare-exchange needs 0.5 vector min/max on average (4 lanes per instruction), the kernel executes close to the theoretical minimum instruction count. Measured issue rate was ~13.7–15.8 G min/max/s vs a ~13–17 G/s peak estimate: ~97% of the vector-issue roofline.

### 2.5 Frequency, power, and virtualization reality

- Sustained vector load can lower clocks via power/thermal management.
- On a shared VM, other tenants compete for CPU time and caches; observed timings varied up to ~2×.
- Thread pinning (`pthread_setaffinity_np`) reduces migration variance; in our data it helped consistency, though the simple version omits it with little average impact.
- 5 vCPUs may be 5 cores or 5 threads on fewer cores depending on host topology; check `lscpu`, but note VMs may hide cache sizes.

✅ **Checkpoint:** Why did stride-1 bubble sort suffer on an out-of-order CPU? Draw the data dependency. Why does branchless code also help SIMD?

🧪 **Experiment:** Write a micro-loop with (a) dependent accumulation, (b) four independent accumulators. Measure. Explain the cycle difference.

---

## Lesson 3 — The memory hierarchy

🎯 **Objectives:** reason about cache lines, locality, false sharing, cache-set conflicts, page faults, and allocator behavior; explain why per-chunk `mmap` mattered for the bubble kernel and why cache tiling helps merge sort.

### 3.1 The hierarchy

```text
 core 0                 core 1                core 2 ...
┌─────────┐            ┌─────────┐
│ L1I/L1D │            │ L1I/L1D │        ~3–5 cycles, tens of KB
└────┬────┘            └────┬────┘
     ▼                      ▼
┌─────────┐            ┌─────────┐        ~10–20 cycles, hundreds of KB–MB
│   L2    │            │   L2    │
└────┬────┘            └────┬────┘
     └──────────┬───────────┘
                ▼
          ┌──────────┐                    ~30–50 cycles, MBs, shared
          │    L3    │
          └────┬─────┘
               ▼
          ┌──────────┐                    ~100–300+ cycles, GB/s bandwidth
          │   DRAM   │
          └──────────┘
```

Caches move data in **cache lines** (typically 64 bytes on ARM64; the VM hides exact geometry). Algorithms that scan sequentially get prefetched and use each line fully. Irregular or conflicting access patterns waste bandwidth and stall.

### 3.2 False sharing and address conflicts

```text
Thread A writes flag[0]  ─┐   same 64-byte cache line
Thread B writes flag[1]  ─┘   → line ping-pongs between cores
```

- **False sharing:** pad per-thread data to cache-line size (our per-thread flags use a 64-byte stride).
- **Cache set/bank conflicts:** in the 5-thread bubble kernel, allocating all five chunks' scratch in one contiguous mapping made it ~2× slower than giving each chunk its own page-rounded `mmap`. Synchronized threads scanning addresses with the same low-order bits can collide in caches/banks/DRAM channels. Separate allocations change the mapping and eliminate the interference. Lesson: **memory layout across threads is part of the algorithm's performance model.**
- **Contiguous chunks per thread** (not strided/interleaved) minimize sharing and maximize sequential locality.

### 3.3 Memory traffic in bubble and merge

- Bubble: each whole-array phase reads and writes 4 MB at n=1M; with ~n phases that is terabytes of traffic. Fusing even+odd phases into a single streaming pass halves traffic (one read/write per element per cycle instead of two). The final kernel was primarily ALU-bound (~3% difference between L1-hot and streaming in a microbenchmark), so fusion's main payoff was also fewer shuffle ops and better register reuse. Don't assume the bottleneck — measure it.
- Merge: recursive merge + copy-back writes each element twice per level. **Ping-pong** merges write each element once per level into the alternate buffer and swap roles. Sorting 8192-element tiles completely before top-level merges keeps tiles cache-resident (cache tiling).

### 3.4 Allocators, page faults, mmap, and timing integrity

- Large `malloc` allocations (4 MB buffers) typically use `mmap`; pages are zeroed and **faulted on first touch**. First touch of a 4 MB buffer can cost milliseconds — comparable to an entire optimized merge sort.
- `mallopt(M_MMAP_THRESHOLD, 128 * 1024)` keeps glibc from raising the mmap threshold after frees, keeping per-chunk buffers page-aligned; measured faster than recycled heap regions for the streaming kernel.
- **Pre-touching scratch** before the timer looks like a speedup but violates **timing integrity** if the baseline paid page faults inside the timer. The optimized programs keep scratch preparation inside the timed call (pool thread creation is the one pre-timer setup in the original harness convention and is identical across versions).
- Huge pages / THP / `MAP_POPULATE` were tested and gave no consistent gain here; pre-faulting work added cost.
- 64-byte alignment of buffers and hot functions was measured; some gains were code-layout noise/sensitivity rather than inherent alignment wins. Measure.

✅ **Checkpoint:** Why does sorting 8192-element tiles beat a single global bottom-up merge pass for cache behavior? Why could one contiguous scratch mapping slow down five synchronized threads?

⚠️ **Trap:** mixing up latency (one pointer chase) with bandwidth (large sequential copies). Both appear in caches but need different fixes.

---

## Lesson 4 — Measuring honestly

🎯 **Objectives:** design and interpret benchmarks under noise; use paired interleaved runs and fresh inputs; compute useful statistics; enforce timing integrity and correctness.

### 4.1 The noise story

During this project the shared VM ran other workloads (one at ~100% CPU), making the same 1M bubble run vary from ~1.0 s to ~2.1 s and merge from ~1 ms to several ms. A single timing is almost meaningless. Rules learned:

1. **Many repetitions**, report minimum, median, p25/p75.
2. **Interleave A and B** in randomized order per round, and analyze the **paired ratio** `candidate / baseline`; both see the same load.
3. **Isolate short kernels** with in-process repeated-call harnesses (call `merge_sort_parallel` 100–2,000 times inside one process, copying the fresh input outside the timer each rep). Process startup/scheduling noise stops swamping a 1 ms kernel.
4. **Use CPU pinning** when appropriate; avoid running benchmarks while doing other heavy work.

### 4.2 Fresh inputs: the fixed-dataset mistake

Early rounds reused one fixed `numbers.bin` and `t_100k.bin`. Even though sorting work is data-independent in our branchless kernels, reusing one file risks overfitting to cache/branch/timing quirks. The corrected protocol: **generate a new random file every paired A/B round**, run baseline and candidate on the same file, and validate over multiple fresh files (10+ at 100k, 4+ at 1M, multiple reps). Two "wins" disappeared under this protocol (agent 10's retuned merge constants were only ~1.5–2.4% median; agent 14's bubble tweak ~1.9%, below the 3% threshold) and were not adopted.

### 4.3 Statistics for performance engineers

- **Use paired differences/ratios**, not independent means: timing drift affects both runs similarly. Report median paired ratio and how many pairs favored the candidate.
- **Median** is robust to scheduling spikes; **min** approximates best achievable clean hardware; **mean** is dominated by outliers on noisy VMs. Report all three when possible.
- **Confidence intervals / bootstrap:** resample paired ratios to get a range. With 12–50 pairs and ±20% noise, a true 5% effect needs many pairs to distinguish from noise.
- **Nonparametric test:** a sign test / Wilcoxon signed-rank on paired ratios tests whether the median ratio differs from 1 without normality assumptions.
- **Effect size and practical significance:** a 1% win is usually not worth complexity; predeclare a threshold (we used >3% consistent paired median) and stick to it.
- **Cold vs warm:** first call includes allocation/page faults; repeated-call harnesses measure steady state. Report which one you are comparing, and keep allocation semantics identical between C and Rust or baseline and candidate.
- **Page cache / file state:** reading input outside the timer is fine and identical; make sure file caching, CPU frequency, and background load are comparable.
- **Cgroups/quota/VMs:** `nproc` may not reflect available CPU quota; a "5-vCPU" VM may effectively deliver fewer cores under host contention. Check with a parallel scaling microbenchmark (ours showed ~4.2× with 5 threads in idle conditions).

### 4.4 Correctness is part of benchmarking

Every candidate was checked for: both outputs sorted; bubble output == merge output; edge sizes `0,1,2,3,5,7,8,9,15,16,17,31,32,33,63,64,65,101,…10007`; duplicates, sorted/reverse arrays, `INT32_MIN/MAX`; thread counts 1–5; plus agent suites comparing multisets against `qsort`, stress loops, and ThreadSanitizer. A rare pool race and a Rust codegen regression were both caught this way.

### 4.5 Timing integrity checklist

- All required setup (scratch allocation, page faults, thread creation unless the harness convention pre-creates a shared pool) happens inside the timed region.
- Baseline and candidate pay the same costs.
- Dataset generation/distribution is not made easier for the candidate.
- Complexity/algorithm rules are preserved.
- Reported output includes correctness checks and exit status.

✅ **Checkpoint:** Why is median paired ratio better than comparing two single medians? Why did a 35% GPU/merge "speedup" from pre-touching scratch get rejected?

⚠️ **Trap:** accepting an improvement that only appears in one noisy run or on one fixed input; declaring victory before correctness checks.

---

## Lesson 5 — Profiling and hardware counters

🎯 **Objectives:** use standard profiling tools to find whether code is branch-bound, dependency-bound, issue-bound, cache-bound, or bandwidth-bound; read hardware counters; use debuggers/sanitizers; know what is unavailable in a VM.

### 5.1 The toolbox

| Tool | What it tells you | Typical command |
|---|---|---|
| `perf stat` | cycles, instructions, IPC, branch misses, cache misses, stalls | `perf stat -e cycles,instructions,branches,branch-misses,L1-dcache-load-misses ./sort_parallel numbers.bin 5` |
| `perf record` / `perf report` | where time is spent (sampling stack PCs) | `perf record -g ./sort_parallel numbers.bin 5; perf report` |
| Flame graphs | aggregated call-stack view | `perf script | flamegraph.pl > out.svg` |
| `callgrind` / `cachegrind` | deterministic instruction/cache simulation | `valgrind --tool=callgrind ./sort_parallel ...` |
| `strace` | syscalls, allocations/mmap patterns | `strace -f -e trace=mmap,munmap,clone ./sort_parallel ...` |
| `taskset` | pin process/threads to CPUs to reduce variance | `taskset -c 0-4 ./sort_parallel ...` |
| `/usr/bin/time -v` | wall/user/system time, context switches, max RSS | `/usr/bin/time -v ./sort_parallel ...` |
| `objdump`, `nm -S` | disassembly, symbol sizes, inlining/spills | see Lesson 12 |
| `perf c2c` (if available) | cache-line contention / false sharing | `perf c2c record ...` |
| Sanitizers | memory/UB/thread bugs | C: `gcc -fsanitize=address,undefined` / `thread`; Rust: `-Zsanitizer=address` or `cargo +nightly` with sanitizer flags |
| `gdb`/`lldb`, `rr` | exact state, replay debugging | breakpoints, watchpoints |

### 5.2 Turning counters into hypotheses

- **High IPC (instructions/cycle) + low branch-miss rate + high vector execution** → compute/issue bound. In our bubble kernel, ~97% of vector issue peak explained why asm rewrites and more unrolling failed.
- **High branch-misses** → branchless/min-max or data layout change (our 4.08 s → 0.78 s scalar win).
- **High L1/L2 miss rate, low IPC** → locality/tiling/alignment or false sharing (our 5.2 s → 1.3 s merge and per-chunk mmap wins).
- **High stalled cycles (memory/frontend)** → dependency chains, pointer-chasing, or instruction cache pressure; split chains or restructure.
- **Low instructions per element** → vectors/wide merges (merge8/16-wide kernel).
- **System time high / context switches** → thread creation, page faults, oversubscription; fix pool/allocator behavior.

**Example reasoning with `perf stat` (conceptual, since VM counters may be restricted):**

```text
# baseline branchy bubble (scalar)
instructions ~ n², branch-misses ~0.5*n² → IPC low, stalls huge
# branchless bubble
instructions similar, branch-misses ~0      → IPC jumps, ~5× speedup
# NEON P8 kernel
vector instructions per element ~0.5 min/max → issue peak ~97% → stop optimizing loop structure
```

If `perf` is unavailable in your VM/container (common in cloud sandboxes), fall back to:
- **wall-time microbenchmarks** (`Instant`/`clock_gettime`) with controlled in-process loops,
- **assembly inspection** to count instructions and look for spills,
- **controlled data-size sweeps** to infer cache effects (1k fits L1, 1M spills to L3/DRAM),
- **valgrind/callgrind** where installed (slow but deterministic instruction/cache models).

### 5.3 Sanitizers and debug builds

- **ThreadSanitizer** on the pool's stress tests verified the epoch barrier after the stale-task race fix. Race bugs can be rare; TSan + stress loops are necessary for custom synchronization.
- **AddressSanitizer / UBSan** catch out-of-bounds, misaligned access, signed overflow, invalid pointers in test runs. Use during development, not on final performance binaries (overhead 2–20×).
- **Rust equivalents:** `-Zsanitizer=address|thread` on nightly or cargo-fuzz/Miri for programs without FFI; our code uses raw pointers/FFI so tests must exercise both native and sanitizer builds.
- **Fuzzing ideas:** random sizes/distributions, malformed input files (short/odd byte length), extreme thread counts, zero-length inputs, memory pressure.

### 5.4 Profiling workflow recipe

1. Reproduce with a stable, in-process harness.
2. Check correctness first.
3. Measure wall time baseline (paired).
4. Inspect disassembly and counters: candidate bottleneck category.
5. Hypothesize one change; make it; verify; benchmark paired.
6. If improved, re-profile; if not, log the result and revert.
7. Stop when repeated approaches hit the roofline and counters show the limiting resource.

🧪 **Experiment:** Run a simple loop on your machine and inspect `perf stat` (or time + objdump if permission is denied). List IPC, branch-misses, cache-misses. Explain which lesson's optimization would help.

✅ **Checkpoint:** If a merge kernel spends time in pointer-chasing with low IPC, high load-use stalls, and ~100% L1 hits, what category of fix applies? (Answer: latency/ILP hidden by interleaving chains or 8-wide steps, not memory bandwidth.)

---

# Part II — Algorithms and parallel thinking

## Lesson 6 — Sorting theory you need for kernel work

🎯 **Objectives:** connect complexity bounds to optimization limits; prove odd-even transposition correctness intuition; understand sorting networks and the 0-1 principle; analyze work/span of chunked bubble and merge tree.

### 6.1 The comparison lower bound

There are `n!` permutations; a comparison decision tree needs `log₂(n!) ≈ n log₂ n − 1.44n` comparisons in the worst case. At `n = 1M`: `~2×10⁷` comparisons for merge vs `5×10¹¹` for bubble. No constant-factor work can close a 25,000× asymptotic gap — hence the final ratio of ~800–1000×.

### 6.2 Bubble sort → odd-even transposition

Classic bubble scans `(0,1), (1,2), …`: overlapping pairs, serial dependency. Odd-even transposition alternates disjoint pair phases:

```text
cycle c, even phase:  (0,1) (2,3) (4,5) (6,7) ...
cycle c, odd phase:     (1,2) (3,4) (5,6) ...
```

Why it sorts (0-1 principle intuition): for any 0-1 input, every phase moves 0s left and 1s right across pairs; after at most `n` phases all 0s are left of all 1s. By the 0-1 principle, a comparator network that sorts all 0-1 sequences sorts all sequences. Work: `n` phases × `n/2` pairs = `Θ(n²)`. Phase bound: after `k` phases each element can move at most `k` positions toward its sorted position, so `n` phases suffice. One even+odd cycle = 2 phases; with `BK=2` cycles fused per memory pass, passes = `ceil(ceil(len/2)/BK)`. This fixed count removes swap checks from the hot loop (early exit saves little on random data: ~0.2–0.4% of phases).

### 6.3 Merge sort and ping-pong buffers

Bottom-up merge sort merges runs of width `w` into `2w`. Naive implementation merges into temp and copies back = 2 writes/element/level. Ping-pong alternates source/destination buffers between levels; total work `O(n log n)`, memory traffic reduced. Cache tiling sorts small blocks (8192 elements) completely while resident, then merges top levels.

```text
level 1: [sorted run] [sorted run] ... → merge pairs into B
level 2: B → merge pairs into A
level 3: A → ...
parity choice: ensure final level writes directly into target buffer (no final full copy)
```

### 6.4 Sorting networks

A sorting network is a fixed sequence of compare-exchanges. Batcher's odd-even mergesort and bitonic sort build networks of `O(n log² n)` comparators. For small runs (8/16/32/…) networks are ideal for SIMD: no branches, predictable instruction sequence. Bitonic merge: given a bitonic sequence (increasing then decreasing, or created by reversing one sorted half), compare elements `dist` apart and min/max them; repeat with halving distance.

Our merge stack uses:
- Batcher **sort16** for 16-element base runs (C auto-SLP-vectorized across 4 blocks; Rust uses a dedicated in-place helper),
- NEON bitonic merges for 16/32/64/128/256 (`merge16_vec`…`merge256_vec`),
- branchless streaming merge beyond that.

### 6.5 Work and span of our parallel algorithms

| Stage | Work | Span / parallel wall |
|---|---|---|
| Odd-even whole array | `Θ(n²)` | `Θ(n)` phases |
| Chunked bubble (fixed T) | `Θ(n²/T)` = Θ(n²) | `~n/T` phases on T threads |
| Merge sort chunks | `Θ(n log(n/T))` | chunk sort single-thread path |
| Merge tree | `Θ(n log T)` | parallel split levels |
| Total merge | `Θ(n log n)` | depth + merge latency |

✅ **Checkpoint:** Why does `n` phases (not `log n`) apply to odd-even transposition? Why is sorting-network code branchless even though it does many comparisons?

---

## Lesson 7 — Parallel patterns and synchronization

🎯 **Objectives:** choose chunking and scheduling strategies; explain memory-ordering requirements in a custom work pool; use merge-path splitting for lock-free parallel merges; hide merge latency with multiple chains; handle buffer parity and load balance.

### 7.1 Data-parallel chunking

```text
 array: [ chunk 0 | chunk 1 | chunk 2 | chunk 3 | chunk 4 ]  = 5 contiguous chunks
 thread:    T0        T1        T2        T3        T4

contiguous: sequential accesses, few cache-line boundaries, no false sharing
strided:    thread i takes elements i, i+T, ... → every cache line shared → bad
```

Contiguous chunks maximize prefetching and locality and make each thread independent for chunk sort. Balanced splitting (`split_at_mut` in Rust; bounds array in C) ensures equal sizes. For merge sort, finer chunking (`k = nthreads * 8` or adaptive 8/16/32) gives the dynamic work pool enough independent tasks per merge level while preserving total `O(n log n)` work; bubble must keep exactly `nthreads` chunks per the complexity contract.

### 7.2 Persistent work pool and memory ordering

```text
 main thread                                  workers (T-1)
 ───────────                                  ───────────────
 write tasks[0..ntasks]                       spin: acquire(epoch) == my_epoch?
 store next_task = 0                                 │
 store completed = 0                                 │
 epoch.fetch_add(1, Release) ──────────────────────► observe new epoch (Acquire)
 drain tasks (fetch_add next_task, Relaxed)          drain tasks
 completed.fetch_add(1, Release)                     completed.fetch_add(1, Release)
 wait acquire(completed) >= nworkers+1                spin for next epoch
 repeat next level
```

- **Release/acquire** establishes happens-before: task-field writes by main are visible to workers that observe the new epoch; worker writes to output/scratch are visible before main observes completion.
- **Relaxed `next_task`** is safe because it only allocates unique task indices; task contents are already published by epoch release/acquire, and completion is tracked separately.
- **Epoch participant barrier** fixed a real race: an earlier version reset task counters and could race with a late worker fetching a stale index, causing duplicate/missing tasks. The fix uses an epoch number so workers only read tasks for their current epoch and main waits for all participants.
- **False sharing:** atomic counters on the same cache line are hot; keep hot atomics separated/padded. Spin loops execute `yield` (`__asm__ volatile("yield")` in C, `core::arch::asm!("yield")` in Rust) to be power-friendly and let sibling threads run.
- **Why a persistent pool?** `pthread_create`/`join` per level costs ~tens to hundreds of microseconds; merge levels at 1M run in ~1 ms, so pool reuse is essential in the optimized file. The clean Rust file uses `std::thread::scope` per chunk-sort call (acceptable overhead there; merge is intentionally simple).

### 7.3 Merge-path splitting: parallel merge without locks

Problem: merging two sorted runs writes outputs in an interleaved order, so two threads can't naively take different input halves. Solution: find a **rank split** so each thread gets a contiguous output range:

```text
A: [ sorted A left ][ sorted A right ]
B: [ sorted B left ][ sorted B right ]
          Output split at rank R = total/2

Find x in [0, lenA], y = R - x in [0, lenB] such that:
  max(A[a0+x-1], B[b0+y-1]) <= min(A[a0+x], B[b0+y])
Binary search on x:
  low  = max(0, R - lenB)
  high = min(R, lenA)
  while low < high:
    x = (low + high) / 2; y = R - x
    if A[a0+x] < B[b0+y-1]: low = x+1    # take more from A
    else:                   high = x
```

Worked example: `A=[1,4,7]`, `B=[2,3,9]`, `R=3` → `low=0, high=3`:
- x=1,y=2: A[1]=4 < B[1]=3? no → high=1
- x=0,y=3: A[0]=1 < B[2]=9? yes → low=1
- result x=1,y=2: left output = A[0..1]=[1] + B[0..2]=[2,3] → [1,2,3]; right = [4,7,9]. No locks; each side reads disjoint slices and writes disjoint outputs.

Recursively split into 4 ranges for 4-way parallelism inside a single merge (`merge_seq_to` vector loop runs 4 independent pointer chains). Split cuts aligned to 4 elements for vector loads. Complexity remains `O(n log n)`; binary search overhead is tiny.

### 7.4 Latency hiding: independent chains

A scalar merge has a serial chain: load both candidates → compare → select → advance pointer. Splitting the output into 2 or 4 interleaved chains gives the out-of-order core multiple independent loads in flight, hiding load-to-use latency. The optimized 4-way merge (`merge_seq_2w` for medium sizes, 4-way vector loop for large sizes) improved single-thread merge throughput substantially. General principle: **if low IPC with high load-use stalls, create independent chains rather than reducing instruction count.**

### 7.5 Buffer parity and leftovers

- In a merge tree with `L` levels, starting in the wrong buffer means final output lands in scratch and needs a full `memcpy` back. Compute `L` and choose the starting buffer so the last level writes into `a`. At 100k this saved ~6–17% of merge time (a single copy).
- When the number of runs is odd, the unpaired run is copied to the destination for the next level (`memcpy`); alignment and parity must be handled for the leftover run too.
- Split cut points aligned to 4 elements reduce vector misalignment.

### 7.6 Load balancing

- Adaptive chunk count for merge (8 small, 16 medium, 32 large `n`; capped by `MAX_THREADS`) balances merge-tree tasks across 5 workers. A dynamic atomic task index balances uneven chunks/slow cores; scoped threads in the simple file each take equal chunks.
- For bubble, chunk sizes are exact `n/T` (balanced by arithmetic); five threads each own one chunk.

✅ **Checkpoint:** In the epoch protocol, which operations need release vs acquire and why? Where might false sharing occur in a pool? Why does merge-path splitting avoid data races even though both threads read the same source arrays?

⚠️ **Trap:** spinning on non-atomic flags (compiler may hoist the load, data race). Forgetting `Release` on task publication can let workers see stale task pointers. Assuming locking is needed for parallel merges when rank splitting works.

---

## Lesson 8 — Branchless code, ILP, and roofline analysis

🎯 **Objectives:** quantify branch misprediction cost; write branchless compare-exchange/merge; identify dependency chains; perform a roofline estimate for a vector kernel.

### 8.1 Branches vs conditional selects

A branch on random data mispredicts ~50% of the time; each misprediction flushes the pipeline (~10–25 cycles), dominating arithmetic. Branchless form uses `csel`/`cmov` or SIMD `smin`/`smax`:

```c
int swap = x > y;
a[i] = swap ? y : x;
a[i+1] = swap ? x : y;
```

Branchless code also enables vectorization because every iteration executes the same operations. Trade-off: it always stores, even when no swap occurs.

### 8.2 ILP and loop structure

```text
stride-1 compare-exchange:
  a[0]..a[1] → store → a[1]..a[2] (waits for store) → ...   serialize

odd-even stride-2:
  (0,1)  (2,3)  (4,5) ... → all independent → overlap/SIMD
```

ILP techniques used:
- stride-2 disjoint pairs,
- processing multiple vectors/streams per iteration (P=8 streams),
- 4 independent pointer chains in merge,
- software pipelining across blocks in the bubble kernel (keeps state for 2 fused cycles while streaming blocks; delays stores by 2 blocks).

### 8.3 Early exit depends on data

Random data needs ~99.6–99.8% of worst-case `n` phases in odd-even transposition; swap tracking added vector compares/reductions and synchronization overhead for ≤0.4% savings — dropped. On sorted data, an early check would win. **Always know your data distribution.**

### 8.4 Roofline calculation for the bubble kernel

- Work per 32-element block per 2 fused cycles: 32 min/max + 4 `vext` vector ops (+ loads/stores).
- 4 lanes per vector, so ~0.5 vector min/max per compare-exchange average.
- Measured NEON vector issue peak ~13–17 G ops/s (shared across vector ALU/ext/load-store issue ports).
- Measured kernel throughput ~13.7–15.8 G min/max/s → ~97% of issue peak; L1-hot vs streaming difference only ~3%; no spills.
- Conclusion: to go faster you must reduce instruction count or use a wider/different ISA (SVE). Further unrolling/stream tweaks were slower or neutral. This is what "hitting the roofline" means.

### 8.5 Why unrolling can lose

- Fusing more cycles (BK=3/4/6/8) or streams (P=10/12/16) caused register spills (32 NEON registers) and 1.2–2.6× slowdowns.
- Manual Rust outer-loop unrolling by 2/4/8 increased code size and register pressure and was slower; GCC's pragma unroll 8 helped the C kernel slightly, but LLVM scheduling differed. Always measure; don't cargo-cult unrolling.

✅ **Checkpoint:** Why did branchless code help bubble but not necessarily sorted data? Why can two independent accumulators or 4-way merge chains speed up code without fewer instructions?

---

# Part III — SIMD and kernel engineering

## Lesson 9 — SIMD and data layouts on ARM64 NEON

🎯 **Objectives:** understand NEON lane model and key intrinsics; choose layouts that minimize shuffles; use sentinel padding for branchless vector tails; diagnose alias/vectorization issues; manage register pressure.

### 9.1 NEON basics

- 32 vector registers (`v0`–`v31`), 128 bits = 4 × `int32` lanes.
- Intrinsics live in `<arm_neon.h>` (C) / `std::arch::aarch64` (Rust).
- Min/max are branchless lane-wise:
  ```c
  int32x4_t mn = vminq_s32(a, b);
  int32x4_t mx = vmaxq_s32(a, b);
  ```
- See the intrinsics table and Rust/FI details in the language guides; key operations: `vld1q/vst1q`, `vminq/vmaxq`, `vextq`, `vrev64q`, `zip/uzp/trn`, `vqtbl1q/vqtbl2q`, `vbslq`, `vcgeq`, `vaddvq`, `vld2q/vst2q`.

### 9.2 Layouts: SoA, AoS, and multi-stream

We tried three layouts for the bubble kernel:

**SoA (split even/odd):** `E[i]=A[2i]`, `O[i]=A[2i+1]`.
- Even pairs are lane-wise `min(E,O)` — no shuffle.
- Odd pairs need shift `O[i]` vs `E[i+1]` (`vextq`), one per vector per cycle.
- Keeping `H = shiftL(E)` saved an extra shift; agent 2 got ~1.35–1.42 s at 1M.

**AoS interleaved (ld2/st2):** stream pairs are contiguous; `vld2q` de-interleaves into even/odd vectors, `vst2q` interleaves back.
- Fused even+odd streaming pass with `INT32_MAX` sentinels gave ~2.0 s at 1M (agent 1).

**P=8 multi-stream AoS blocks (final):** 8 streams interleaved so a 32-element block contains 4 groups × 8 streams, laid out as `[S0 lanes0..3][S1 lanes0..3]...[S7 lanes0..3]`.

```text
logical positions:  group0: 0 1 2 3 4 5 6 7   group1: 8 9 10 ... 15  group2 ... group3 ...
vector block:       S0 = [pos0, pos8, pos16, pos24]   (lane l = group l's stream 0)
                    S1 = [pos1, pos9, pos17, pos25]
                    ...
                    S7 = [pos7, pos15, pos23, pos31]

even phase:  compare streams (S0,S1),(S2,S3),(S4,S5),(S6,S7) lane-wise   ← no shuffle!
odd phase:   compare (S1,S2),(S3,S4),(S5,S6) lane-wise + boundary S7/S0 via vext
```

Within-group odd pairs need no shuffles; only the boundary pair S7 of group `l` with S0 of group `l+1` uses `vext`, amortizing shuffle cost over 8 streams. This was the fastest layout (~1 s) and uses 2 fused cycles per streaming pass with software pipelining across blocks.

### 9.3 Sentinel padding

Round each chunk up to a full block multiple and fill unused slots with `INT32_MAX`. Since min/max never moves the maximum earlier than real data in ascending compare-exchange, sentinels stay at the tail and never corrupt valid data. Pack/unpack loops copy only `q < len`. This removes tail handling from the vector loop. A `INT32_MIN` left-halo idea in a cache-blocking experiment had a correctness fix required; direction of sentinels matters.

### 9.4 Register pressure and spills

There are 32 NEON registers; each array of vectors (`EV[2][8]`, `in[8]`, `B[8]`, ...) must live in registers across steps to avoid spills. The P=8/2-cycle configuration is spill-free; adding streams/cycles crosses the limit. Spills show in disassembly as stack loads/stores inside loops (`ldr q, [sp, ...]`). Unrolling giant bodies increases live ranges; sometimes smaller rolled code is faster.

### 9.5 Auto-vectorization pitfalls

- Compilers vectorize loops only when legal/profitable; runtime **alias checks** may be inserted if pointers might overlap. In the Rust port, `sort16_blocks` was vectorized with an alias check that failed when `dst == src` (the real in-place chunk parity), silently falling back to scalar → 26% slower block sorting. Fix: dedicated `sort16_blocks_inplace` (one pointer) + out-of-place version.
- Microbenchmark dead-code elimination: timing a function whose output is never used can measure nothing. Always consume results (checksum/sorted assert).
- Hand-written intrinsics vs auto-vectorization: GCC auto-vectorized our simple odd-even stride-2 C loop with `ld2/st2` in early experiments; explicit intrinsics gave deterministic P=8 behavior.

✅ **Checkpoint:** Why does the P=8 layout need fewer shuffles than split E/O? Why is `INT32_MAX` the right padding value for ascending sorts? Why did Rust's `sort16_blocks` fall back to scalar?

---

## Lesson 10 — Case study: building the bubble kernel

🎯 **Objectives:** follow an optimization campaign step by step, understanding what each experiment revealed and why most "more aggressive" variants failed.

### 10.1 The journey

```text
939 s  sequential bubble
  │  1. branchless compare-exchange        (~5× at 100k)
  │  2. odd-even transposition phases (parallel + stride-2 ILP)
  │  3. 5-thread parallel + spin barrier + unroll
  ▼
31 s   whole-array parallel odd-even
  │  4. chunk into 5 chunks (work n²/(2T)) + merge runs
  ▼
5.2 s  chunked parallel bubble
  │  5. NEON fused padded ld2/st2 streaming kernel (agent 1)
  ▼
2.0 s
  │  6. split E/O arrays, software-pipelined BK=2 cycles, per-chunk mmap
  │     (agent 2)
  ▼
1.35–1.42 s
  │  7. P=8 multi-stream AoS, 2 fused cycles, no spills (agent 11)
  │  8. unroll/pragma + alignment tuning (agent 12)
  ▼
~0.96–1.03 s  final (fresh-input quiet median; noisy machine ~1.2–1.6 s)
```

### 10.2 What each step teaches

1. **Branchless:** 50% mispredicts dominate scalar random-data compare-exchange. Conditional selects/min-max remove them.
2. **Odd-even phases:** disjoint pairs unlock multi-thread parallelism and intra-thread ILP. Fixed phase count removes swap tracking.
3. **Chunking:** algorithmic work reduction within complexity contract; each thread works independently; merge cost lower order.
4. **Fusion:** combining phases halves passes; vectorized/pipelined version avoids the serial carry trap of naive scalar fusion.
5. **Padding/sentinels:** uniform vector loops without tails.
6. **Layout:** P=8 amortizes the unavoidable shuffle; more streams spill registers.
7. **Memory allocation:** per-chunk mmap avoids cache/bank conflicts; page-aligned, 64B aligned scratch.
8. **Micro-tuning:** unroll/pragma/alignment can give a few percent but are compiler-dependent; measure.

### 10.3 Rejected ideas (and why)

- Scalar fused streaming: serial carry dependency made it slower (1.28 s vs 0.78 s at 100k).
- Explicit NEON `vrev64/min/max/vbsl` per 4 elements: slower than compiler `ld2/st2` structure at the time (1.25 s vs 0.78 s).
- `P`/`BBK` sweeps: spills or extra shifts per element.
- Hand-written AArch64 asm BK=2 rewrite: neutral; ALU issue bound.
- Early exit/swap tracking: random data needs ~99.7% of phases; tracking overhead > savings.
- L1 temporal blocking with halo/ping-pong global buffers: 2–20% slower.
- Aligned-store buffer shift, `ld1/st1` pair variants, prefetch, hugepages: neutral/slower.
- Manual Rust unroll 2/4/8: slower due register pressure; kept rolled kernel.
- Larger chunk count: disallowed (would erode quadratic complexity intent).

✅ **Checkpoint:** What is the ALU-issue roofline calculation for the P=8 kernel? Why did "more fusion" hurt? Which optimization gave the largest single reduction in *work* vs *instruction cost*?

---

## Lesson 11 — Case study: building the merge sort

🎯 **Objectives:** follow merge sort from 60 ms sequential to ~1.3 ms parallel; understand ping-pong, sorting networks, branchless SIMD streaming merge, parallel splitting, pool design, parity, and cache tiling.

### 11.1 The journey

```text
60 ms sequential recursive merge + branchy merge + copy-back
  │  ping-pong bottom-up, branchless merge, insertion base
  ▼
~15 ms parallel chunk sort + parallel merge tree (pthreads)
  │  4-way split merges, interleaved chains, persistent atomic work pool,
  │  finer chunking (8/16/32 adaptive), cache tiling 8192
  ▼
~4–5 ms
  │  Batcher sort16 base runs, NEON bitonic merges 16..256,
  │  branchless 8-wide streaming merge, vqtbl2 shuffles, alignment/parity
  ▼
~1.2–1.4 ms at 1M (fresh-input median ~1.3 ms)
```

### 11.2 Key building blocks

**Ping-pong bottom-up sort** (per chunk): insertion/base network sorts small runs, then iterate widths doubling, alternating `src`/`dst` buffers. Avoids copies; parity choice ensures result ends in target.

**Sorting networks**:
- Batcher **sort16** for 16-element runs; fixed comparator sequence, data-independent, branchless; SIMD-friendly.
- NEON **bitonic merges** for 16/32/64/128/256:
  - `sort4_asc`, `bitonic_merge4_asc`, `bitonic_merge4_pair_asc` (paired permutation via `vqtbl2q_u8`),
  - `merge16_vec`, `merge32_vec`, `merge64_vec`, `merge128_vec`, `merge256_vec`, `merge_vec_n`.
- Widths ≥512 use the streaming merge instead of larger bitonic networks (measured faster).

**Branchless merge**:
```c
int take = a[i] <= b[j];
out[k++] = take ? a[i] : b[j];
i += take; j += !take;
```
No unpredictable branch.

**8-wide streaming SIMD merge** (large widths):
```text
load A0..A3 (4x4 ints), load B0..B3 reversed-lane pairs
m0 = min(A0, rev(B3)), m1 = min(A1, rev(B2)), ...
lo = min(m0,m1), hi = max(m0,m1)
bitonic_merge4_pair_asc(lo, hi) → emit 8 sorted outputs
count mask lanes where B >= A → advance A by count, B by 8-count
```
Four independent chains (from 2/4-way split) interleave to hide latency. The comparison mask count is computed via `cmge` + `add` + horizontal `addv`.

**Merge-path parallel splits** (Lesson 7.3) partition each pair merge into 2 or 4 disjoint output ranges; split-cut alignment (4 ints) helps vector loads.

**Pool**: explicit epoch protocol with release/acquire and participant barrier; persistent threads pre-created before timer; type-0 merge tasks, type-2 chunk-sort tasks (bubble uses type-3). A rare stale-task race was fixed by epoch barrier; verified with TSan.

**Buffer parity/alignment**: compute level count, choose starting buffer so final result is in `a` without a final full copy; align chunk bounds and split cuts; tile chunks 8192.

### 11.3 Rejected ideas

- 5–8-stream merges, 16-output steps, alternative bitonic4 shuffles: faster in L1-hot microbench but slower in full cold parallel runs (spills/tails).
- Larger vector bitonic widths (>256): slower.
- 8-way scalar chain splits: register spills in full workload.
- Hugepages/THP/`MAP_POPULATE`/pre-touch outside timer: neutral or timing-integrity violation.
- Larger/smaller `k`, thresholds: adaptive 8/16/32 best; k>64 slower.
- Branchy scalar tail: faster on sorted/repeated-data microbench due branch-training, slower on fresh random data.
- Additional tuning rounds (agents 10, 14): below 3% threshold on fresh inputs.

✅ **Checkpoint:** Why is ping-pong better than merge+copy-back? Why does 8-wide vector merge compute pointer advance from comparison masks? Why does the pool's epoch barrier prevent stale task reads?

---

## Lesson 12 — Compilers, disassembly, and codegen craft

🎯 **Objectives:** choose compiler flags; inspect assembly/symbol sizes; diagnose inlining, spills, alias checks, and layout effects; compare C and Rust codegen.

### 12.1 Flags that mattered

- C: `gcc -O3 -march=native -funroll-loops -pthread` (plus `-Wall -Wextra`).
- Rust: `rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort`.
- `-march=native`/`target-cpu=native` enables native ISA/scheduling; non-portable binary.
- `codegen-units=1` gives LLVM whole-crate inlining; `panic=abort` removes unwind overhead.
- Tested and mostly neutral/slower: LLVM unroll-count/runtime-unroll flags, `-Ofast`, `-fno-tree-vectorize`, `-mcpu=apple-m1/m2|cortex-a76|neoverse-n1`, `-C llvm-args=--align-all-functions=6`.

### 12.2 Reading the machine code

Tools: `objdump -d binary | awk '/<func>:/,/^$/'`, `nm -S --size-sort binary`, `grep` for `smin/smax/vext/tbl/ldp/stp` and spills (`[sp`).

What we learned by looking:
- **C vs Rust bubble kernel:** C compiled 0xea8 bytes (GCC unroll pragma), Rust 0x1ec bytes rolled; per-chunk throughput equal/slightly better in Rust — code size ≠ speed.
- **Rust `rev4_lanes`:** C single `tbl`, Rust `rev64+ext`; explicit `vqtbl1q_u8` matched, though merge gap was elsewhere.
- **Sort16 alias fallback:** LLVM's alias check fell back to scalar for in-place pointers (Rust) — fixed with separate in-place function. GCC vectorized C in-place loop directly.
- **Outlining:** C kept `merge_seq_to`, `merge64_vec`, `bitonic_merge64_inplace` out-of-line; Rust `inline(always)` merged into a huge function; `#[inline(never)]` matched C codegen and helped merge performance. Conversely `#[inline(always)]` is right for tiny hot helpers.
- **TLS vs atomics:** C `__thread` threshold → Rust `thread_local!` was replaced by `AtomicUsize`; simple and fast for a numeric threshold.
- **Dead-code elimination** in microbenchmarks: always consume output with a checksum or sortedness assert.

### 12.3 Compiler-specific source shaping

- Split in-place vs out-of-place loops to help vectorizers prove disjointness (`sort16_blocks` / `sort16_blocks_inplace`).
- Keep hot loops in separate `#[inline(never)]`/noinline functions to isolate alias analysis and avoid caller register pressure.
- Avoid `restrict`/raw pointer aliasing hazards: C used `restrict` in kernel signatures; Rust relies on raw pointer separation and per-buffer functions (Rust has no stable `restrict` keyword for raw pointer params).
- Use constant-loop bounds / const generics (`vextq_s32::<1>`) so compilers materialize immediates.
- Measure layout/alignment effects; they can shift performance a few percent and are compiler/toolchain-specific.

✅ **Checkpoint:** What does `nm -S` tell you that `objdump` alone does not? Why can `#[inline(always)]` make code slower? What is a runtime alias check and when does it hurt?

---

# Part IV — Engineering and capstone

## Lesson 13 — Cross-architecture and portability

🎯 **Objectives:** understand what is ARM64/NEON-specific, map techniques to other ISAs (AVX2/AVX-512, SVE/SVE2), use runtime dispatch, and audit portability assumptions.

### 13.1 ISA mapping table

| Concept | ARM64 NEON (this repo) | ARM64 SVE/SVE2 | x86 AVX2 / AVX-512 |
|---|---|---|---|
| Vector width | 128-bit: 4×i32 | scalable: 128–2048-bit (VL-dependent) | 256-bit 8×i32 / 512-bit 16×i32 |
| Intrinsics | `std::arch::aarch64::*`, `<arm_neon.h>` | `svint32_t` ACLE/SVE intrinsics | `std::arch::x86_64::*`, `<immintrin.h>` |
| Min/max | `vminq_s32`/`vmaxq_s32` | `svmin_s32`/`svmax_s32` | `_mm256_min_epi32`/`max` |
| Compare mask | `vcgeq_s32` (vector mask) | predicate registers (`svcmpge`) | `_mm256_cmpgt_epi32` |
| Horizontal count | `vaddvq_s32` | `svcntp`/reduction | `_mm256_movemask_epi8` or horizontal add |
| Lane permute | `vext`, `zip/uzp/trn`, `tbl` | `svtbl`, permute intrinsics | `vpermq`, `vpshufb`, `vpermd` |
| Shuffle-table | `vqtbl1q/vqtbl2q_u8` | `svtbl`/`svtbl2` | `vpshufb` (+ `vpermd`) |
| Vector ALU lanes | 4 | scalable | 8 or 16 |

Porting the P=8 kernel in principle: the algorithm is layout-driven; on AVX2 you can keep 8 streams as 8-lane vectors or use 4-stream 8-lane layouts, but register file is 16 YMM registers (32 ZMM on AVX-512) changing spill thresholds. SVE's predicate registers change mask counting and allow vector-length-agnostic kernels.

### 13.2 Runtime dispatch

- **AArch64 feature detection:** `is_aarch64_feature_detected!("neon")` (always true on AArch64 baseline? NEON is mandatory; optional features like SVE, AES, dotprod need checks). Use `#[target_feature(enable = "sve")]` unsafe functions and dispatch at runtime, or `-C target-feature=+sve` for a specialized binary.
- **x86:** `is_x86_feature_detected!("avx2")`; compile baseline + `#[target_feature(enable = "avx2")]` variants; runtime select. Avoid global `target-cpu=native` binaries for distribution.
- **Build portability:** this repo targets AArch64 Linux with glibc assumptions (pthread_t layout, `mallopt` constants, `cpu_set_t` 128 bytes, MAP_ANONYMOUS=0x20, little-endian). For other targets, replace FFI with `libc` crate/cross-platform APIs and provide NEON/AVX/SVE or scalar kernels.

### 13.3 Portability audit checklist

- [ ] Is CPU feature use gated or documented as a hard requirement?
- [ ] Are FFI ABI types/constants target-specific? (pthread_t, off_t, cpu_set_t, mmap flags, mallopt)
- [ ] Is endianness assumed? (`i32::from_le_bytes`, vector table byte order)
- [ ] Is thread count detection safe in containers/cgroups?
- [ ] Does the algorithm still meet complexity/performance requirements with narrower/wider vectors?
- [ ] Are clean/simple fallbacks available where intrinsics are unavailable?

✅ **Checkpoint:** Which parts of the code would change first on x86-64? Which would stay identical? (Hint: merge-path split, parity, pool; only vector kernels and syscall FFI change.)

---

## Lesson 14 — Robustness, safety, and undefined behavior

🎯 **Objectives:** enumerate failure modes (malformed input, OOM, integer limits, data races, UB), understand language-specific safety differences, and use sanitizers/tests appropriately.

### 14.1 Input and resource robustness

- **Malformed files:** size not multiple of 4 → error and exit; empty file (n=0) → valid (both sorts return immediately); huge file → allocation failure prints "out of memory"/Rust `expect`/`process::exit(1)`.
- **Thread counts:** clamp to `[1, 64]`; parse failures fall back to default/1 rather than panic; tasks handle `n < threads` by clamping chunks to `n` and treating empty/size-1 chunks correctly.
- **Size arithmetic:** `n * size_of::<i32>()` on 64-bit for realistic 1M is safe; a hardened version would check overflow/allocation sizes before casting to `usize`/`i32` task indices (our task bounds use `i32` in places, limiting n < 2³¹; fine for benchmark, worth noting).
- **Cleanup/exit:** main flushes output, checks outputs, frees/unmaps scratch, joins pool workers, returns status 0/1; Rust `process::exit` does not run destructors, so manual cleanup precedes it in the optimized file.

### 14.2 Undefined behavior in C/Rust kernels

- **C:** out-of-bounds pointer arithmetic, signed overflow, misaligned typed access, strict aliasing/effective type violations, data races on non-atomic shared data, `restrict` violations, calling FFI with wrong ABI/types. Our C uses raw pointers + `restrict` carefully; sentinel sizes guarantee in-bounds; `-fsanitize=address,undefined` and `-fsanitize=thread` should be run on tests.
- **Rust:** `unsafe` blocks must uphold pointer validity, in-bounds, initialization, no aliasing violations (`&mut` exclusivity), and no data races on `UnsafeCell`/`static mut`. `ptr::offset`/`offset_from` same-allocation requirement; `transmute` layout requirement; `copy_nonoverlapping` non-overlap. The `unsafe impl Sync for PoolWrap` is the key soundness promise.
- **Both:** mirror-sentinel reasoning for correctness (max sentinel with ascending compare-exchange; left-halo min sentinel experiments needed careful handling); race conditions in custom pools (fixed epoch barrier); panic/unwind across FFI boundaries (Rust uses `panic=abort`; C has no exceptions).

### 14.3 Verification strategy

1. Edge-case suite (sizes, threads, distributions).
2. Differential testing vs a trusted sort (multiset equality / `qsort`).
3. Stress loops (many repeated calls, varied sizes) for allocator/pool bugs.
4. Sanitizers: ASan/UBSan + TSan on test builds.
5. Fuzz targets: random binary files, random thread counts, malformed sizes.
6. Deterministic replay if a race surfaces (thread scheduler stress, `rr` if available).

⚠️ **Trap:** performance testing with sanitizers enabled misunderstands speed; use sanitizers for correctness campaigns and release flags for benchmarks.

---

## Lesson 15 — The full campaign, results, and what remains

🎯 **Objectives:** connect every technique to measured outcomes; understand trade-offs among optimized C, optimized Rust, and clean Rust; recognize when to stop optimizing.

### 15.1 Results table (1M ints, 5 threads; noisy VM)

| Version | Key techniques | 1M bubble | 1M merge |
|---|---|---:|---:|
| Original `sort.c` | branchy scalar, sequential | 939.36 s | 60.40 ms |
| Parallel odd-even whole array | branchless, parity phases, spin barrier, pinning | 31.44 s | 15.2–38 ms |
| Chunked bubble + merge tree | 5 chunks, bubble chunks + merge | 5.24 s | 15–26 ms |
| Agent 1 | NEON fused padded bubble kernel (`INT32_MAX`, `ld2/st2/vext`) | 2.02 s | ~11.3 ms |
| Agent 2 | split E/O BK=2 pipeline, per-chunk mmap; NEON merge networks, split merges, work pool | ~1.35–1.42 s | ~4–5 ms |
| Agent 3 | wider NEON merges, pool race fix | ~1.28 s | ~3.0–3.8 ms |
| Agent 4 | finer merge chunking, persistent timed scratch | ~1.18–1.23 s | ~2.3–2.5 ms |
| Agent 5 | NEON 4-way streaming merge, paired bitonic, parity | ~1.20 s | ~1.7–2.2 ms |
| Agent 7 | 8-wide SIMD merge, cache tiling, fixed bubble cycles | ~1.16 s | ~1.37–1.5 ms |
| Agent 8 | parity-aligned chunks (no final memcpy) | ~1.16 s | ~1.3 ms |
| Agent 9 | width-specialized loops, Batcher sort16, vqtbl2 | ~1.2 s | fresh 1.31 vs 1.47 ms |
| Agent 10 | retuned k/alignment/block | not adopted | below threshold |
| Agent 11 | P=8 multi-stream AoS bubble; aligned merge splits | −5–15% bubble | −9% at 1M |
| Agent 12 | unroll 8 + aligned(64) hot merge functions | −7–9% bubble | neutral |
| Agent 13 | broad sweep | no improvement | no improvement |
| Agent 14 | BP6/BBK3 large-chunk | ~1.9% med (below 3%) | neutral |
| Final C/Rust port | agent 12 + Rust parity fixes | ~0.96–1.03 s | ~1.2–1.4 ms |
| Clean Rust | compact kernel, scoped threads, scalar merge | within 0–5% | ~13–16 ms |

Overall: bubble ~930–950× faster than sequential baseline; merge ~45× faster; merge vs bubble ratio ~800–1000×.

### 15.2 What Rust taught

- Same intrinsics → same ISA; performance differences came from **compiler codegen**: in-place sort16 alias fallback (~26% of block sort), inlining/outlining and scheduling, TLS vs atomic threshold, register-pressure response to unrolling.
- The optimized Rust matches or slightly beats C on the kernels in in-process harnesses (block sort 2.232 vs 2.220 ms; merge 0.951 vs 0.939 ms; single-thread merge 3.97 vs 4.09 ms), and the clean Rust trades merge speed for 4× smaller code while keeping overall runtime nearly identical because bubble dominates.
- Details are in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md); C-side details in [C_TECHNIQUES.md](C_TECHNIQUES.md).

### 15.3 Remaining ideas and boundaries

**Out of scope / forbidden by the complexity contract:**
- Replacing bubble sort with a faster algorithm, increasing chunk count with `n` (turns quadratic into O(n log n)-ish), radix/counting sorts for merge.

**Unexplored / possible future work within constraints:**
- **ARM SVE/SVE2** kernels (vector-length-agnostic P=stream layouts; predicate masks for compares), or x86 AVX2/AVX-512 ports (8/16-lane vectors; 32 zmm registers change spill thresholds).
- **Better clean simple merge:** parallel top-level merges with scoped threads, safe chunk count tuning, simple 2-way interleaved scalar merge to hide latency (still clean, maybe 2× faster merge), while keeping bubble kernel.
- **Cache geometry measurement:** pointer-chasing latency benchmark, per-core cache size sweeps, to understand the per-chunk mmap/bank effect quantitatively on a given machine.
- **Alternative synchronization:** lock-free task queues or smaller atomic handshakes for the pool; test on more topologies (hyperthreading, NUMA). Currently the fixed 5-vCPU VM limits these insights.
- **Huge pages with `madvise`/THP tuning**, non-temporal stores (likely not useful: data reused), prefetch hints in merge tails (previous attempts neutral/slower).
- **Rust nightly `portable_simd`** to express kernels once and generate NEON/SVE/AVX code, checking codegen quality vs intrinsics.
- **Autotuning** chunk counts/thresholds at runtime based on measured hardware (careful: thresholds must not encode complexity changes; bubble chunk count fixed to thread count).
- **Formal verification** of sentinel/layout invariants and pool protocol with model checking (e.g., loom-style exploration for Rust), plus fuzzing for input robustness.

### 15.4 When to stop

Stop when: correctness is fully verified, counters/disassembly show you are at a hardware roofline (vector issue, memory bandwidth, or latency ceiling), further micro-ideas are consistently below your practical-significance threshold on fresh inputs, and independent reviewers fail to find improvements. Then document the roofline, the rejected paths, and the trade-offs — that documentation is the final optimization deliverable.

---

# Part V — Course materials

## Labs

**Lab 0 — Build and baseline.** Generate 100k and 1M inputs; run all four binaries; record CLI output and verify sorted/match flags. Write a script that runs a binary 5 times and prints min/median of both stages.

**Lab 1 — Measurement under noise.** Run two versions (e.g., compiled with/without `-funroll-loops`) interleaved on 10 fresh 100k files; compute paired ratio medians and count wins. Explain why min vs median differ under load.

**Lab 2 — Branchless & ILP.** Write a microbenchmark comparing:
- (a) branchy swap loop,
- (b) branchless min/max swap loop,
- (c) stride-2 odd-even phases.
Use random data; verify states/checksums; inspect assembly for `csel`/`smin/smax`; explain speed ratios.

**Lab 3 — Parallel chunks.** Implement 5-thread chunked bubble (scoped threads) and merge the 5 sorted runs. Measure 1..5 thread scaling and total work reduction. Verify edge sizes.

**Lab 4 — SIMD layout.** Implement a NEON/auto-vectorized even-odd phase loop over a padded chunk with `INT32_MAX` sentinels. Compare scalar branchless vs vectorized; verify correctness on odd/small sizes.

**Lab 5 — Cache & allocator.** For the 5-thread bubble kernel, compare one contiguous scratch allocation vs per-chunk aligned allocations/mmap. Measure with in-process repetitions; explain differences via cache/bank conflicts and alignment.

**Lab 6 — Parallel merge.** Implement merge-path split (binary search) to split a pair merge into 4 output ranges; verify disjointness and sortedness; compare with sequential merge. Extend: build a simple persistent work pool with an epoch barrier; stress test + TSan if available.

**Lab 7 — Disassembly diagnosis.** Reproduce the Rust sort16 alias fallback: compile `sort16_blocks` loop with in-place pointers; inspect disassembly for alias-check branches; implement `sort16_blocks_inplace`; measure the difference.

**Lab 8 — Profiling.** Use `perf stat` (or fallback timing/size sweeps) on 100k/1M sorts. Identify IPC, branch-miss, cache-miss behavior for branchy vs branchless vs SIMD. Write a short bottleneck diagnosis.

**Lab 9 — Portability planning.** Take the P=8 bubble kernel and sketch the equivalent AVX2 and SVE layouts (lane count, register count, masks, permutes). What code changes are needed? Which parts of the program are already portable?

**Lab 10 — Clean vs optimized trade-off.** Measure your clean Rust implementation vs optimized on fresh inputs; report per-stage ratios and end-to-end ratio; write a recommendation for a library use case (latency-sensitive vs maintainability-sensitive).

---

## Lab answer keys and hints

- **Lab 0:** Use `Instant`/`clock_gettime`; don't include input generation or file reading in timings; ensure both outputs pass checks. Min ≈ best clean run; median ≈ typical noisy; report variance.
- **Lab 1:** Paired ratios cancel load drifts; with 10–20 pairs expect noise ±10–20% on a shared VM. A 3% effect likely needs more reps or quieter conditions. Use bootstrap CI.
- **Lab 2:** (b) removes ~50% branch mispredicts (~5× on 100k scalar). (c) removes store→load dependency (~3.5× per compare vs stride-1). Check checksum to prevent DCE.
- **Lab 3:** Total comparisons drop from `n²/2` to `n²/(2T)`; runtime should approach ~work reduction + merge cost; verify with `T=1..5`.
- **Lab 4:** Sentinels must be `INT32_MAX`; padding to 8/32-element block alignment; pack/unpack only `q < len`. Check odd lengths (`101`, `1001`) and threads 1–5.
- **Lab 5:** Contiguous shared scratch can cause same-set/bank conflicts across synchronized threads (~2× slower in our run); separate page-rounded mappings fixed it. Alignment to 64 bytes also matters for vector loads and cache lines.
- **Lab 6:** Split condition: find `x,y` with `x+y=R`, `low=max(0,R-lenB)`, `high=min(R,lenA)`, binary search `A[a0+x] < B[b0+y-1]`. Output ranges `[out0,out0+R)` and `[out0+R,out0+total)` disjoint. Pool protocol needs epoch Release/Acquire, `completed` participant count, stop flag.
- **Lab 7:** LLVM inserts runtime checks when it can't prove `dst` and `src` ranges don't overlap; with equal pointers the check fails and it takes the scalar fallback. Separate in-place function (single pointer) lets it vectorize; block sort improved from 2.82 to 2.23 ms.
- **Lab 8:** Branchy bubble: high branch-misses/low IPC; branchless: low branch-misses/higher IPC; SIMD kernel: high vector issue, near-peak ops/s, ~3% L1 vs streaming delta. Merge: cache misses/latency in scalar merges → split chains/vectorization/tiling.
- **Lab 9:** AVX2: 8×i32 lanes, 16 YMM regs; AVX-512: 16 lanes, 32 zmm; SVE: vector-length-agnostic predicates, `svtbl`. Reusable: algorithms, chunking, merge path, pool, parity. Changes: intrinsics, mask handling (`movemask` vs predicates vs `addv`), table shuffles, FFI/syscalls, build flags.
- **Lab 10:** Clean Rust keeps bubble within ~0–5% (dominates total); merge ~13–16 ms vs ~1 ms so overall ~99% but per-stage merge is traded for simplicity. Recommend optimized for latency-critical merge; clean for maintainability when total runtime is bubble-dominated.

---

## Quiz and answers

1. **Why does branchless compare-exchange beat a branch on random data?**
   ~50% branch misprediction costs 10–25 cycles each; conditional selects/min-max execute with fixed cost and enable SIMD.
2. **Why can odd-even phases run in parallel and how many phases are needed?**
   Pairs in a phase are disjoint; at most `n` phases (n/2 even+odd cycles) sort by the 0-1 principle / displacement argument.
3. **What is the purpose of `INT32_MAX` padding in the bubble chunk?**
   Inert maximum sentinels let vector blocks run without scalar tails; min/max with ascending order never moves max into the valid prefix.
4. **Latency vs throughput example from this project?**
   Interleaving 2/4 merge chains hides load-to-use latency (throughput improves without fewer instructions); branchless/SIMD improves issue throughput.
5. **Why did per-chunk `mmap` beat contiguous scratch?**
   Avoids cache set/bank conflicts from synchronized same-stride addresses across threads; page-rounded separate mappings also give alignment/isolation.
6. **What does the pool epoch barrier guarantee, and what race did it fix?**
   Release/acquire publishes tasks to workers and completion back to main; prevents stale task fetch/reset races between batches.
7. **How does merge-path splitting allow lock-free parallel merge?**
   Binary-search rank split divides output into disjoint ranges with disjoint input slices, so threads read/write independently.
8. **Why ping-pong merge sort over merge+copy-back?**
   Each level writes each element once instead of merge write + copy write; parity eliminates final copy.
9. **State the 0-1 principle and its use.**
   A comparator network sorts all inputs iff it sorts all 0-1 inputs; proves bitonic/odd-even networks and justifies SIMD sorting networks.
10. **Why did Rust's sort16 loop fall back to scalar, and how was it fixed?**
    LLVM runtime alias check failed for in-place `dst==src`; split into out-of-place and in-place functions, allowing vectorization.
11. **Why is clean Rust still ≥90% overall performance despite slower merge?**
    Bubble (~1 s) dominates ~99.9% of total; extra 12 ms merge is ~1%; overall stays comparable. Per-stage merge is intentionally traded for simplicity.
12. **Name three benchmark pitfalls and mitigations.**
    Fixed dataset → fresh random files per round; noise → interleaved paired ratios/medians + in-process harnesses; timing integrity → identical timed regions/setup (no pre-touch outside timer); microbenchmark DCE/L1 distortion → checksums + full-workload validation.
13. **Why does unrolling sometimes slow code?**
    Register pressure/spills, increased live ranges, instruction cache; our manual Rust unroll 2/4/8 on P=8 kernel was slower than rolled.
14. **What is a roofline and what were our two ceilings?**
    Performance bound by compute issue vs memory bandwidth/latency; bubble hit ~97% vector issue peak; merge hit memory/issue plateau with 8-wide loop and ~134-instruction no-spill body.
15. **What portability assumptions exist?**
    AArch64 NEON baseline, glibc FFI signatures/constants (`pthread_t=usize`, 128-byte cpu_set_t, mallopt=-3, mmap flags), little-endian, `target-cpu=native` non-portable binaries, `i32` task bounds limits n.

---

## Cheat sheet

### Formulas

- Bubble work whole array: `n(n-1)/2 ≈ n²/2` compare-exchanges (pair comparisons).
- Odd-even phases: ≤ `n`; cycles = `ceil(n/2)`; fused passes with K cycles `= ceil(ceil(n/2)/K)`.
- Chunked bubble (T chunks): total work `n²/(2T)` = Θ(n²) for fixed T; per chunk ~`n/T` phases.
- Merge comparison lower bound: `log₂(n!) ≈ n log₂ n − 1.44n`; merge levels `ceil(log₂ n)`.
- P=8 block step (2 cycles): 32 vector min/max (4 lanes each) + 4 `vext` per 32 elements; ~0.5 vector min/max per compare-exchange.
- Amdahl: `S(P) ≤ 1 / (s + (1-s)/P)`.
- Ping-pong: each element read+write once per merge level (vs twice with copy-back).
- False sharing padding: 64 bytes (typical cache line).
- Alignment of scratch: `(ptr + 63) & !63`; allocate `+16` i32 slack.

### Commands

```bash
# Generate input
python3 generate.py -n 1000000 -o numbers.bin [--seed N]
# C builds
gcc -O3 -march=native -pthread -o sort sort.c
gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra -o sort_parallel sort_parallel.c
# Rust builds
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
  -o sort_parallel_rs sort_parallel.rs
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
  -o sort_parallel_simple_rs sort_parallel_simple.rs
# Disassembly / symbols
objdump -d binary | awk '/<func>:/,/^$/' | less
nm -S --size-sort binary | grep -E 'merge|bubble|pool'
# Profiling / tools
perf stat -e cycles,instructions,branches,branch-misses,L1-dcache-load-misses ./sort_parallel numbers.bin 5
perf record -g ./sort_parallel numbers.bin 5 && perf report
taskset -c 0-4 ./sort_parallel numbers.bin 5
valgrind --tool=callgrind ./sort_parallel_rs numbers.bin 5
strace -f -e trace=mmap,munmap,clone ./sort_parallel numbers.bin 5
gcc -O1 -g -fsanitize=address,undefined -pthread -o sp_asan sort_parallel.c
gcc -O1 -g -fsanitize=thread -pthread -o sp_tsan sort_parallel.c
```

### Optimization decision tree

```text
Slow loop?
 ├─ Many branches on unpredictable data?       → branchless / min-max / sorting network
 ├─ Loop-carried dependency / low ILP?         → split chains, stride-disjoint phases, interleave
 ├─ Issue-bound with scalar instructions?       → SIMD vectors, reduce ops (P=8 layout, 8-wide merge)
 ├─ Spills / register pressure?                 → reduce fusion/unroll/live state, outline functions
 ├─ Cache misses / low IPC with memory stalls?  → tile, contiguous chunks, alignment, prefetch,
 │                                                fix false sharing/set conflicts
 ├─ Sync overhead / thread idle?                → persistent pool, finer tasks, merge-path splits
 └─ Hidden copies/parity/page faults?           → ping-pong parity, alignment, check allocator/mmap
```

### Review checklist for any performance claim

- [ ] Same timed region and setup in baseline/candidate
- [ ] Fresh random inputs per paired round; same file for both at each round
- [ ] Multiple intervals; paired ratio median/min reported; noise acknowledged
- [ ] Correct on edge sizes, duplicates, extremes, thread counts
- [ ] Complexity/algorithm constraints respected
- [ ] Codegen inspected if a micro-optimization is claimed
- [ ] Concurrency changes audited for races/memory ordering

---

## Glossary

- **ALU/vector ALU**: execution pipelines for scalar/128-bit SIMD arithmetic.
- **Amdahl's law**: speedup bound from serial fraction.
- **AoS / SoA**: array-of-structs vs structure-of-arrays layouts.
- **Alias check**: compiler-inserted runtime pointer overlap test guarding vectorization.
- **Branch misprediction**: wrong speculative direction → pipeline flush.
- **Cache line / set / bank**: cache transfer block; mapping/conflict structures.
- **CPI/IPC**: cycles per instruction / instructions per cycle.
- **Dead-code elimination (DCE)**: compiler removes unused work; hazard for microbenchmarks.
- **Epoch barrier**: generation-number synchronization in the pool.
- **False sharing**: threads write distinct data sharing a cache line.
- **Fused cycles**: performing multiple odd-even cycles per memory pass.
- **ILP / span / work**: instruction-level parallelism; longest dependency chain; total ops.
- **Lane**: one element of a SIMD vector (e.g., int32 lane of a 128-bit NEON register).
- **Load-to-use latency**: delay between load and dependent use.
- **Merge path**: rank partition of two sorted inputs via binary search.
- **NEON**: ARM Advanced SIMD (128-bit, 4×i32).
- **Ping-pong**: alternating buffers between merge levels.
- **Release/acquire**: atomic ordering pair establishing happens-before.
- **Roofline**: bound by max(issue/compute, memory bandwidth).
- **Sentinel padding**: inert boundary values avoiding tails.
- **Sorting network / 0-1 principle**: fixed comparator sequence; correctness test on 0-1 inputs.
- **Store-to-load forwarding**: CPU forwards just-stored data to a dependent load.
- **Timing integrity**: equivalent required work inside timed region for both versions.
- **TLS (thread-local storage)**: per-thread variables (`__thread` / `thread_local!`).
- **TLB / huge pages**: page translation cache; larger pages reduce misses.
- **Work/span**: total ops / critical path.

---

## Further reading

- Hennessy & Patterson, *Computer Architecture: A Quantitative Approach* — pipelines, memory hierarchy, ILP, parallelism.
- Ulrich Drepper, *What Every Programmer Should Know About Memory* — caches, memory systems, allocators.
- Agner Fog, *Optimizing Software in C++* and instruction tables — branchless patterns, microarchitecture.
- ARM Architecture Reference Manual / Arm NEON Programmer's Guide — NEON semantics and intrinsics.
- K. E. Batcher, “Sorting Networks and Their Applications” (1968).
- G. M. Amdahl, “Validity of the single processor approach…” (1967).
- Lam, Rothberg & Wolf, “The Roofline Model: A Practical Guide for Program Performance Evaluation” (2009).
- Donald Knuth, *The Art of Computer Programming, Vol. 3: Sorting and Searching*.
- Mara Bos, *Rust Atomics and Locks* — memory ordering and concurrency (Rust specifics in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md)).
- GCC/LLVM optimization and loop-vectorizer documentation; Rust `std::arch` docs; C companion details in [C_TECHNIQUES.md](C_TECHNIQUES.md).

---

### Closing note

Performance engineering is layered and empirical. Branchless code, chunked work, SIMD width, cache layout, parallel splitting, and compiler codegen compound only when each is measured honestly and matched to the actual bottleneck. The final lesson is knowing when to stop: when both kernels sit at their hardware rooflines, further attempts yield sub-threshold gains, and the engineering choice becomes one of **trade-offs** — maximum speed versus clean, maintainable code — documented with reproducible evidence.
