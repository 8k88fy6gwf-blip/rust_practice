# The Optimization Journey
## From 939 Seconds to One Second — Every Wall, Every Detour, Every Idea

> **What this document is.** The chronological story of this project, told as a journey. Every chapter begins with a **wall** (a measured roadblock), shows the evidence, explains just enough theory to understand it, describes what was tried (including what failed), shows the result, and ends with what wall came next. The other documents are the reference library for the journey:
>
> - [README.md](README.md) — quickstart, repo map, syllabus
> - [OPTIMIZATIONS.md](OPTIMIZATIONS.md) — the full topical course (pipelines, caches, SIMD, parallel algorithms, profiling, statistics, portability, labs, cheat sheets)
> - [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) — Rust language deep-dive (ownership, `unsafe`, atomics, FFI, macros, LLVM findings)
> - [C_TECHNIQUES.md](C_TECHNIQUES.md) — C language deep-dive (`restrict`, attributes, pthreads, C11 atomics, system calls)
>
> **How each chapter works:**
>
> ```text
> WALL → EVIDENCE → HYPOTHESIS → THEORY BOX → CHANGE → RESULT → DEAD ENDS → NEXT WALL
> ```
>
> The "Go deeper" links point to the exact lessons/documents where the theory is developed.

---

## Cast of characters and starting line

- **The input:** 1,000,000 random `int32` numbers, 4 MB binary file written by `generate.py`.
- **The two contestants:** bubble sort (must remain Θ(n²), parallelized over 5 chunks) and merge sort (must remain comparison-based O(n log n)).
- **The machine:** ARM64 Linux VM, 5 vCPUs, NEON 128-bit SIMD (4 × i32 lanes), GCC 15.2, Rust 1.102, Python 3.14. Shared and noisy.
- **The goal:** make both as fast as possible, honestly, with correctness and complexity constraints intact.

### Starting line — the original sequential program

`sort.c` implemented straightforward C:

- Bubble: nested loops with `if (a[i] > a[i+1]) swap` on random data, single thread.
- Merge: classic recursive merge sort copying back from a temp array each level, branchy merge comparison.
- A quick 100k sanity check showed **4.082 s** bubble vs **0.005 s** merge.

Then the full 1M run:

| Stage | Time | Why (first diagnosis) |
|---|---:|---|
| Bubble sort | **939.360 s** (~15 min 39 s) | ~`n²/2 = 5×10¹¹` compare-exchanges, branchy, stride-1 dependent, one core |
| Merge sort | **60.409 ms** | O(n log n) but branchy, single-thread, copy-back per level |

The 15-minute bubble run felt absurd, and the ratio (~15,550×) was entirely explained by `n²` vs `n log n`. The obvious question: *how fast can each get within its complexity class, and what does the hardware actually limit us to?*

```text
TIMELINE AT A GLANCE
─────────────────────────────────────────────────────────────────────────────
 939 s ████████████████████████████████████████████████████  sequential bubble (1M)
  31 s ████                                                 parallel odd-even, branchless
 5.2 s █                                                    chunked bubble + merge runs
 2.0 s ▌                                                    NEON fused padded kernel
 1.4 s ▌                                                    split E/O pipelined kernel
 1.0 s ▌                                                    P=8 multi-stream NEON kernel
 0.96-1.03 s final optimized C/Rust (fresh inputs, quiet machine)
─────────────────────────────────────────────────────────────────────────────
 Merge: 60 ms → ~15–38 ms → ~4–5 ms → ~3 ms → ~2 ms → ~1.3 ms
─────────────────────────────────────────────────────────────────────────────
```

---

## Chapter 1 — The branch that guessed wrong a trillion times

**Wall:** The first 100k run of scalar bubble took **4.082 s**, far more than arithmetic suggested.

**Evidence:** The inner loop was:

```c
if (a[i] > a[i+1]) swap(a, i, i+1);
```

On random data the comparison is true ~50% of the time — essentially random for a branch predictor.

**Theory box — branch prediction and misprediction.**
Modern CPUs speculate past branches, predicting a direction and executing ahead. A correct guess is nearly free; a wrong guess flushes the pipeline and restarts, costing roughly 10–25 cycles. At ~50% misprediction on ~5×10⁹ comparisons for 100k elements, misprediction penalties dominate all arithmetic. Removing data-dependent branches is one of the highest-leverage scalar optimizations.

**Change:** Replace the branch with a conditional select / min-max:

```c
int swapped = x > y;
a[i]     = swapped ? y : x;
a[i + 1] = swapped ? x : y;
```

Compiles to `csel` (conditional select) instructions with no data-dependent control flow.

**Result:** At 100k, single-thread bubble dropped from **4.082 s → ~0.78 s** (~5.2×).

**Dead ends / lessons at this wall:** The branchless version always writes both elements, even when no swap occurs; on random data the misprediction savings crush the extra store cost. On nearly sorted data the opposite might hold — data distribution matters.

**Next wall:** Even the branchless loop was running at ~6 G pair compares/s on a single thread, but the CPU could do more if iterations were independent. And 5 cores were sitting idle.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 2 (pipelines, branch prediction), Lesson 8 (branchless code, ILP); C/Rust code snippets in [C_TECHNIQUES.md](C_TECHNIQUES.md) and [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md).

---

## Chapter 2 — Every iteration was waiting on the previous one

**Wall:** Branchless code helped, but the loop still couldn't reach peak scalar throughput, and only one core worked.

**Evidence:** Classic bubble's adjacent pairs overlap:

```text
iteration i:   [a[i], a[i+1]]     writes a[i+1]
iteration i+1:        [a[i+1], a[i+2]]   reads what was just written
```

**Theory box — store-to-load forwarding and ILP.**
When a load reads an address just written by a previous store, the CPU forwards the stored value, but with a short latency (roughly 4–5 cycles on many cores) and a dependency chain. Iteration `i+1` cannot fully overlap iteration `i`. To run fast, a loop needs **independent** chains (instruction-level parallelism), which out-of-order execution can overlap.

**Change:** Recognize that bubble sort has a parallel-friendly sibling: **odd-even transposition sort**. Alternate disjoint pair phases:

```text
even phase: (0,1) (2,3) (4,5) (6,7) ...
odd  phase:   (1,2) (3,4) (5,6) ...
```

Within a phase, pairs never overlap: iterations are independent (ILP + SIMD), and threads can process disjoint chunks of pairs simultaneously with no locks on data. Add a custom low-latency spin barrier between phases, pin threads to CPUs, and use a fixed upper bound on phases (≤ n phases; one even+odd cycle = 2 phases).

**Theory box — why odd-even transposition sorts.**
By the 0-1 principle, a comparator network sorts all inputs iff it sorts all 0-1 inputs. For any 0-1 input, each phase shifts 0s left and 1s right across pair boundaries; after `n` phases every 0 is left of every 1. Equivalently, each element can move at most one position toward its final place per phase, so `n` phases suffice. The kernel therefore runs a fixed pass count and needs no swap tracking or early-exit flags.

**Result (100k):** branchless scalar 1-thread **0.78 s**, 5 threads **0.38 s**. At 1M: **39.8 s** bubble / **37.6 ms** merge (first parallel merge version: chunk sort + pthreads + split merges). An optimized single-thread comparison at 1M was ~75.8 s.

**Dead end / discovery:** Five threads gave only ~2× speedup, not 5×. The work itself (`n²/2 = 5×10¹¹` pair compares) had barely changed; and barriers/memory traffic limited scaling. A separate microbenchmark confirmed the machine *could* scale ~4.2× for pure compute, so the bottleneck was the algorithm's huge serial-ish work per phase and memory/branch costs, not the VM.

**Next wall:** Even at ideal 5× scaling, 75.8 s / 5 ≈ 15 s — nowhere near where a 5-chunk parallel bubble should land. We were still doing `n²/2` work over the whole array. **The next big lever was reducing the work.**

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 6 (odd-even proof, work/span), Lesson 7 (parallel patterns), Lesson 2.2 (dependencies).

---

## Chapter 3 — A trillion comparisons is too much work (the complexity contract)

**Wall:** Whole-array odd-even had ~5×10¹¹ pair compare-exchanges. No amount of SIMD on that work would reach ~1 s without an enormous constant factor.

**Idea:** Split the input into `T = number of threads = 5` contiguous chunks. Each thread odd-even-sorts its own `n/5` chunk (work `(n/5)²/2`), then merge the 5 sorted runs using the merge-sort machinery (lower order, O(n log 5)).

**Theory box — fixed-k chunking and the complexity contract.**
Total comparisons `5 × (n/5)²/2 = n²/10`, a 5× reduction, still **Θ(n²)** because `k=5` is fixed. If `k` grew with `n` (e.g., one chunk per 1000 elements), the "bubble" stage would become O(n) and the merge sort would do the real work — cheating the constraint. So chunk count stayed tied to thread count. This is a key evaluation idea: *asymptotic class is only meaningful together with which parameters are fixed.*

**Change:** `bubble_sort_parallel`: split into 5 chunks, one thread per chunk runs odd-even transposition, then merge the 5 sorted runs.

**Result:** At 1M, bubble dropped **31.4 s → 5.24 s** (~6×). Merge (using bottom-up ping-pong chunks + merge tree) ~15–26 ms.

**Dead end inside this step — stride-1 strikes again:** The first attempt at chunk sorting used a classic `for i in lo..hi` bubble pass. Even at 100k with 5 chunks it took **2.78 s** (vs 0.78 s for odd-even). The stride-1 store→load dependency from Chapter 2 reappeared *inside* each chunk. Switching each chunk's inner loop back to odd-even stride-2 phases made 100k chunked bubble **0.067 s** — a 40× difference for that version. Lesson: reusing the right inner loop matters as much as the outer parallel split.

**Other experiments at this point:**
- Fusing even+odd phases into one scalar streaming pass: **slower** (1.28 s vs 0.78 s single-thread at 100k) because of a serial carry dependency chain. (Vectorized fusion later solved this differently.)
- Aligning buffers to 64 bytes: neutral in this test; cache-line alignment matters for SIMD loads, but there were bigger fish.
- Fixed pass count without swap tracking: removed compare/OR overhead from the hot loop; saved a few percent (~0.5–1% in final kernel; fixed ceil(len/2) cycles are provably sufficient).
- Early exit checks: random data needs ~99.6–99.8% of worst-case phases, so tracking overhead exceeded savings — dropped.

**Next wall:** 5.24 s is still 5× slower than the final ~1 s, and merge at 15–26 ms is 10–20× away from ~1.3 ms. The loop bodies were scalar and the cache/instruction layout wasn't tuned. **Time for SIMD, better memory layout, and many small experiments.**

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 1.2 (complexity contract), Lesson 6 (sorting theory), Lesson 10 (bubble case study).

---

## Chapter 4 — Can vector instructions read our mind? (first SIMD walls)

**Wall:** Scalar branchless odd-even ran at maybe a couple pair compares per cycle. NEON can do 4 int32 min/max per instruction. How do we map odd-even pair comparisons onto 4-lane vectors?

**First attempts and walls:**
- **Naive NEON per-pair vectorization** (`vrev64`/`vmin`/`vmax`/`vbsl` on 4-element blocks) was tested in an early C experiment and was **slower** than GCC's auto-vectorized/`ld2` code (1.25 s vs 0.78 s at 100k single thread). Data movement/permuting ate the lane gains.
- **Fused scalar pass** was already shown slower because of the serial carry dependency (Chapter 3).

**Theory box — SIMD lanes, de-interleaving, and layout.**
NEON registers are 128 bits = 4 × int32 lanes (32 vector registers). Lane-wise `vmin/vmax` does 4 compare-exchanges per instruction, but only if the two elements of each pair sit in corresponding lanes. For adjacent pairs `(2k, 2k+1)`, you can either:
- **de-interleave** the chunk into even/odd arrays `E[i]=A[2i], O[i]=A[2i+1]` so even pairs are lane-wise aligned; odd pairs need a shifted `E` (`vext`), or
- use **`ld2q`/`st2q`** structured loads/stores that split even/odd lanes on load and interleave on store, or
- lay out data in **streams** so most pair comparisons align without shuffles.

Shuffles (`vext`, `zip/uzp/trn`, `tbl`) are vector ALU ops too; minimizing them is as important as maximizing min/max.

**Change (Agent 1's breakthrough via salvaged work):** Pad each chunk to a multiple of 8 with `INT32_MAX` sentinels. Stream 8-element blocks: `vld2q_s32` de-interleaves into E/O vectors; even phase is lane-wise min/max; odd phase compares O with a one-lane-shifted E; store with `vst2q_s32`. Swap masks are tracked only every 64 cycles for early exit. Because `INT32_MAX` can never swap into real data in ascending order, no tail handling is needed.

**Result:** 1M bubble **5.24 s → 2.02 s** (~2.6× from this kernel alone; also ~2× vs the pre-NEON chunked baseline in agent comparisons). Merge at this stage ~11 ms.

**Dead ends at this wall:** Multiple NEON layouts were tested in the agent workspace (cand1–cand5); a simpler explicit `vrev64`-based NEON version was slower than compiler-generated `ld2/st2`; the winning padded fused streaming version was candidate 5. (API failures cut two agents short; their workspace candidates were evaluated by hand and the best was adopted — a practical footnote on running agent loops.)

**Next wall:** 2.0 s was good but still ~2× from 1 s; the kernel's shuffle count and memory passes could be reduced further. And merge was still slow. **Bring on the layout and microarchitecture work.**

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 9 (NEON and layouts), Lesson 10 (bubble case study); intrinsics tables in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) §7 and [C_TECHNIQUES.md](C_TECHNIQUES.md) §8.

---

## Chapter 5 — Shuffles, cache conflicts, and a faster bubble (Agent 2)

**Wall:** The padded fused kernel still paid several shuffles and memory passes; the P=2 (even/odd) representation wasn't the only layout. Also, 5 threads seemed slower than the per-chunk work predicted.

**Discoveries:**
1. **Split E/O pipeline with BK=2 fused cycles:** Store chunk as `E[i] = A[2i]`, `O[i] = A[2i+1]`. Even pair: `Ee=min(E,O)`, `Oe=max(E,O)`. Odd phase: `O'=min(Oe, shiftL(Ee))`, `H'=max(Oe, shiftL(Ee)) = shiftL(E')`. Keeping E in shifted form H saves one shuffle; fuse K=2 cycles per pass so memory traffic halves; BK=2 was the sweet spot (larger K spilled registers).
2. **Cache-set/bank conflict surprise:** Putting all five chunks' scratch into one contiguous allocation made the 5-thread bubble kernel **~2× slower** than separate page-rounded `mmap` allocations (or per-chunk allocations). Synchronized threads scanning buffers with identical address strides can collide in caches/banks; separate mappings also give page alignment. `mallopt(M_MMAP_THRESHOLD, 128K)` kept the buffers mmap-backed instead of recycled heap.
3. **Merge sort also needed a rethink:** Replace recursive copy-back with **bottom-up ping-pong** chunks (one read/write per element per level instead of two) + **branchless merges**. Add **NEON sorting networks** for small runs (sort16/Batcher; bitonic merges 16/32/64/…), **split-based parallel merges** (merge-path binary search divides a pair's output into disjoint ranges for parallel threads; 2-way/4-way chains hide load-to-use latency), and a **persistent atomic work pool** avoiding `pthread_create` per level.

**Theory box — ping-pong, latency hiding, and parallel merge.**
- Merge+copy-back writes each element twice per level; ping-pong alternates source/destination buffers, write once per level. Parity must be planned so the final result lands in the desired buffer.
- A scalar merge has a load→compare→select→advance dependency chain; splitting into 2 or 4 independent pointer chains gives out-of-order execution multiple loads in flight.
- Merge-path splitting: binary search finds `(x,y)` with `x+y=R` such that the left output of size `R` uses exactly `A[0..x]` and `B[0..y]`. Disjoint output ranges → lock-free parallel merge. Work remains `O(n log n)`.

**Result:** 1M bubble **~1.35–1.42 s**, merge **~4–5 ms** (~2.5–3× faster than the previous merge). Both kernels much closer to the hardware.

**Next wall:** The merge pool had a rare intermittent wrong result, and merge still had several percent to gain. Also, the bubble kernel could be pushed with better merge networks and exact cycle math.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 3 (cache hierarchy/conflicts), Lesson 7 (merge-path, pools, latency hiding), Lesson 11 (merge case study); C-side `mmap`/`mallopt`/atomics details in [C_TECHNIQUES.md](C_TECHNIQUES.md).

---

## Chapter 6 — The bug that only appeared sometimes (Agent 3)

**Wall:** Merge outputs occasionally mismatched between threads on rare stress runs; plus merge networks/tuning could be pushed.

**Root cause hunt:** Persistent pool used a task array and an atomic `next_task`. When a level finished, main reset counters for the next level. A slow worker could wake late, fetch a stale index, run a duplicate task, or signal completion at the wrong moment. Classic race hidden by timing.

**Theory box — happens-before and epoch barriers.**
Atomics are not just counters; they define synchronization:
- Main writes tasks, then publishes with a **Release** store/`fetch_add` on `epoch`.
- Workers spin on `epoch` with **Acquire** loads, so they see all task writes.
- Workers finish and increment `completed` with **Release**.
- Main waits for `completed == nworkers + 1` with **Acquire** before reusing task slots.
Replacing a "reset counters" scheme with an **epoch/participant-arrival barrier** makes every batch a separate generation; workers cannot confuse generations. ThreadSanitizer + stress runs verified it.

Other gains in this round: wider NEON merge levels (bitonic merges), tuned thresholds, cleaned pool startup. Also tamed the spin hint (`yield`) and ticket atomics.

**Result:** 1M bubble **~1.28 s**; merge **~3.0–3.8 ms** (~25% improvement). Correctness stress tests and TSan clean.

**Next wall:** Merge was getting close to 3 ms; the next gains came from smarter task granularity and avoiding setup costs — while being careful not to cheat the timer.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 7.2 (pool protocol), Lesson 4.5 (timing integrity); Rust memory-ordering details in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) §5; C atomics in [C_TECHNIQUES.md](C_TECHNIQUES.md) §5.

---

## Chapter 7 — Fairness and finer tasks (Agent 4)

**Wall:** Merge's 3 ms included a mix of chunk work, serial tails, and copies; task granularity was coarse (one chunk per thread). And one candidate tried to "win" by moving work outside the timer.

**Timing-integrity incident:** An agent pre-touched/allocated the persistent merge scratch **before** starting the clock (and pre-created the pool), yielding an apparent ~14–20% merge gain. We rejected that framing: the baseline paid page-fault/allocation costs inside the timed call. The proper comparison kept all sort work inside the timer (pool creation before timer was the baseline's established convention; scratch pre-touch stayed inside the sort call). Re-measured fairly, finer-grained chunking still gave a real ~30% win at 1M (merge harness ~3.5 ms → ~2.4–2.6 ms).

**Change:** Merge sort uses **finer chunking** (`nthreads * 8` runs, capped) so the dynamic work pool has many independent tasks per level and can absorb uneven core speeds/jitter. Total `O(n log n)` work unchanged; chunk sorting targets the buffer parity that makes the merge tree finish in `a` without a final copy. Bubble unchanged.

**Result:** 1M bubble **~1.18–1.23 s** (run-to-run noise), merge **~2.3–2.5 ms**.

**Next wall:** The merge streaming loop was scalar-ish for big widths; could vectorize 4-way merges and paired bitonic permutations.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 4.5 (timing integrity), Lesson 7 (work distribution/parity), Lesson 11.

---

## Chapter 8 — Streaming merges, shuffled bitonic pairs (Agent 5)

**Wall:** Merge at ~2.5 ms; large-width merges were scalar branchless and pointer-chain latency-bound.

**Change:** A **4-way streaming vector merge** for large base widths: use NEON `vmin/vmax` on 4-element vectors with reversed-lane loads of the right run, paired `bitonic_merge4_pair_asc` permutations, `vqtbl2` table lookups for lane permutations, mask-count pointer updates; also buffer-parity alignment to avoid final copies. (Agent 5's API session ended with a billing error; its workspace candidate v3 was verified independently and adopted.)

**Result:** 1M merge **~1.7–2.2 ms** (~30% faster), bubble unchanged. Paired A/B on fresh files validated improvements for merge.

**Dead end context:** 5–8-stream scalar merges and wider bitonic variants were faster in L1-hot microbenchmarks or neutral in full workload; kept the simpler 4-chain streaming step.

**Next wall:** Merge and bubble were still not at their final ~1.3 ms/~1 s. The measurement story was about to change fundamentally.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 9 (lane layout, bitonic merges), Lesson 11.2 (streaming merge); intrinsics details in language guides.

---

## Chapter 9 — The dataset that wasn't random enough (the measurement crisis)

**Wall:** All timings so far had been done on the **same fixed 1M file** (`numbers.bin`) and a fixed 100k file. Early in the agent loop, the user asked: *"btw you do use random 1M everytime right? ur not optimizing over the same set of numbers"*.

**The admission and correction:** No — the same fixed random sample was reused every round. Even though our branchless kernels are data-independent in instruction count, a fixed sample risks overfitting to cache/branch/timing quirks and undermines trust. Protocol changed:

1. **Generate a fresh random file every paired A/B round** (new seed/OS randomness).
2. Run baseline and candidate on that **same** fresh file, **interleaved** in randomized order.
3. Validate across multiple fresh files (10+ at 100k, 4+ at 1M, multiple reps) with medians/paired ratios, not single runs.
4. Require a consistent **>3% paired median** improvement to adopt.
5. Keep correctness/edge tests (sizes 0..10007+, duplicates, extremes, threads 1..5) as gate.

**Theory box — statistics for noisy shared machines.**
Wall times on a noisy VM varied up to ~2×. Single runs and unpaired means mislead. Paired ratios (`cand/base` per interleaved round) cancel drift; medians resist scheduling spikes; min approximates clean best; bootstrap CIs and sign tests tell you whether a 3–5% effect is real; cold vs warm runs differ due to page faults/alloc-fill. In-process harnesses (hundreds of repeated calls in one process) make sub-millisecond kernels measurable despite scheduler noise.

**Consequence:** From then on, new candidates were verified on fresh inputs; prior adopted gains were algorithmic/codegen (still valid), and every later agent used the stricter protocol. The protocol later rejected two candidates that looked good on limited/fixed-ish samples:
- Agent 10's merge retuning: fresh 100k ~2.4%, 1M ~1.5% paired median (below 3%) → not adopted.
- Agent 14's large-chunk bubble variant: ~1.9% median at 1M → below threshold; not adopted.

**Next wall:** Continue extracting real, reproducible gains from merge/kernels under this stricter measurement.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 4 (measurement/stats), Lesson 5 (profiling/counters), Lesson 13/15 (methodology, campaign).

---

## Chapter 10 — Eight outputs at a time and the parity copy (Agents 6–8)

**Wall:** Merge was ~2 ms and needed fewer instructions per element; a hidden final copy and tuning were still on the table.

- **Agent 6:** tried GCC/LLVM unroll pragmas (4/8/16/32) on the bubble kernel; measurable only ~1–3%, inconsistent → no verified >3% gain, not adopted. (Kernel was already near vector-issue limit.)
- **Agent 7:** the big merge win:
  - **8-wide branchless SIMD merge step**: load 4 vectors from each sorted run, reverse lanes of B side, min/max, paired bitonic merge of 4-vectors, emit **8 sorted outputs per pointer update**, count how many A elements were consumed via comparison mask (`cmge` + add + `addv`), advance pointers by count and complement, four independent chains interleaved.
  - **Paired sort4/Batcher sort16 base runs**, **cache tiling (8192)** in chunk sort, vector bitonic merges disabled at widths ≥512 where streaming wins; exact fixed bubble cycle count (no swap tracking); tuned thresholds.
  - Result: 1M merge **~1.37–1.5 ms** (~20% faster, fresh-verified), bubble ~same (~1.16 s).
- **Agent 8:** found that at 100k the merge tree's level parity left the final result in the temp buffer, triggering a single-threaded ~400 KB `memcpy` back. Sorting chunks directly into the buffer that parity-aligns the merge tree (so the final level writes into `a`) removed it: 100k merge ~16% faster; 1M ~1.3 ms. Bubble unchanged.

**Theory box — parity and hidden copies.**
A merge tree of `L` levels ping-pongs between buffers. If you always start in `a`, the result ends in `a` only when `L` is even (depending on initial chunk output location). Choosing the chunk output buffer parity (`levels & 1`) eliminates the final copy. At 1M that copy was a tiny fraction of 1.3 ms; at 100k it was a noticeable chunk of total merge time. Always include "hidden" copies in the cost model; big-O hides them.

**Next wall:** More merge constant-factor work (networks/tables), and bubble still at ~1.16 s needed one more layout breakthrough.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 11 (merge stack), Lesson 9 (vector layouts); instruction details in language guides.

---

## Chapter 11 — Batcher networks, vqtbl2, and the multi-stream bubble layout (Agents 9–11)

**Walls and gains:**

- **Agent 9:** width-specialized merge loops (removing per-pair branch chains), scalar Batcher sort16 base network, fused paired bitonic4 permutation into two `vqtbl2q_u8` lookups. Fresh-input validation (100 fresh 100k files; 20 fresh 1M files): 100k merge ~9% faster, 1M ~6–11% faster; bubble unchanged. Internal repeated-call harness confirmed ~9–10%.
- **Agent 10 (rejected):** swept chunk counts/alignment/tile sizes; fresh-input validation showed only ~2.4% (100k) and ~1.5% (1M) median — below threshold; rejected. Valuable as a demonstration that the measurement protocol works.
- **Agent 11 (bubble breakthrough):** The bubble kernel was ALU-bound with ~1 shuffle (`vext`) per 2 cycles. Idea: keep the layout but **spread streams more widely**: **P=8 interleaved streams** arranged as 32-element blocks `[S0 lanes0..3][S1 lanes0..3]…[S7 lanes0..3]`. Even pairs align lane-wise without shuffles; odd pairs mostly align; only the cross-group boundary S7/S0 needs `vext`, amortized over 8 streams. Fuse 2 cycles per pass; no vector register spills (32 NEON registers); layout plus `#pragma GCC unroll`/alignment.
  - Result: fresh-input bubble **−5–15%** (100k ~5–9%; 1M ~10–11% in agent tests; our verification ratio ~0.85–0.95); merge ~9% faster at 1M in merge-only paired runs (split alignment tweaks), ~neutral/4% at 100k.
  - Bubble 1M reached **~1.0–1.2 s**; merge ~**1.2–1.5 ms**.

**Theory box — why P=8 amortizes shuffles.**
Split E/O needed one `vext` per vector per cycle because odd pairs cross vector boundaries. P=8 arranges 8 consecutive positions across 8 stream vectors: even pairs `(0,1),(2,3),(4,5),(6,7)` are lane-wise pairs of stream vectors (no shuffle); odd pairs `(1,2),(3,4),(5,6)` also lane-wise; only the pair `(7, next-group-0)` crosses vectors and needs a shift. Shuffle cost per element drops by ~4× compared with P=2 layouts. The cost: more vector state; going to P=10/12/16 or BK=3+ spilled registers and slowed down. P=8/BK=2 is the spill-free point near the issue roofline (~97% of vector issue peak; kernel body ~32 min/max + 4 `vext` per 32 elements per 2 cycles).

**Next wall:** Micro-tuning and the roofline; how far can we push before diminishing returns?

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 9 (layouts/sentinels), Lesson 10.2–10.3 (P=8), Lesson 11.2 (vqtbl2 networks).

---

## Chapter 12 — The endgame and the roofline (Agents 12–14)

- **Agent 12:** Added `#pragma GCC unroll 8` on the bubble kernel main loop and `__attribute__((aligned(64)))` on four hot merge functions (the code address layout shift from changing bubble code had caused a ~6–7% merge regression). Fresh validation: bubble ~−7–9% (1M 6/6 paired wins, ratio ~0.927; 100k ~0.908), merge neutral. Adopted.
- **Agent 13:** Broad sweeps of bubble BP/BBK, unroll, flags, merge thresholds, chunk counts, hugepages, bitonic widths, TLB, etc. **No candidate achieved consistent >3% improvement.** The kernels were at the hardware issue limits.
- **Agent 14:** Found a tiny ~1.9% median at 1M with a BP6/BBK3 variant only for large chunks (neutral at 100k), below the 3% adoption threshold; not adopted.

**Stop:** The user capped the loop at agent 14 (strict "three consecutive failures" wasn't reached: agents 13 and 14 were the two final non-qualifying rounds). Roofline evidence explained why:
- Bubble kernel ~97% of measured NEON vector issue peak; no spills; 32 `vmin/vmax` + 4 `vext` per 32-element/2-cycle block is near theoretical minimum instruction count; memory vs L1 only ~3% difference; early exit gives <1% on random data.
- Merge loop ~134 instructions, no spills; 8-wide vector merge; remaining costs are memory/tasks/synchronization; 5–8-stream variants, wider bitonic, hugepages etc. were neutral/slower.

**Final fresh-input numbers (1M, 5 threads; noisy machine):**
- Bubble ~**0.96–1.03 s** (quiet fresh median; noisy runs 1.2–1.6 s).
- Merge ~**1.2–1.4 ms**.
- 100k: bubble ~10–13 ms, merge ~0.13–0.18 ms.
- Overall ~**930–950×** faster bubble than the original sequential; ~**45×** faster merge; ratio ~800–1000×.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 8 (roofline), Lesson 12 (compilers/disassembly), Lesson 15 (campaign, remaining ideas, stopping rule).

---

## Chapter 13 — Same algorithm, different compiler: the Rust port wall

**Wall:** After the C version was optimized, the task: port it to Rust while preserving performance. The first Rust `sort_parallel.rs` compiled and was correct, but A/B showed **bubble ~2% slower**, **merge ~10% slower** on fresh files. Why would identical algorithms and NEON intrinsics differ?

**Investigation (how to chase codegen gaps):**
1. Build **in-process repeated-call harnesses** for C and Rust to beat process/scheduler noise: Rust merge still ~13% slower single-thread → not just threading.
2. Microbench individual kernels: Rust's merge16/32/64/128/seq and merge_seq_to were **equal or faster**; sort16 standalone looked equal, but later this microbench was found to be **dead-code eliminated** (no sink!) — a lesson in measurement.
3. Instrument the 8192-tile **block sort** stage: Rust 2.78 ms vs C 2.20 ms (~26% slower). Stage breakdown by merge width showed the entire gap was in **`sort16` base runs**: C 0.23 ms, Rust 0.83 ms — 3.6× slower in context.
4. Disassembly revealed LLVM **auto-vectorized** `sort16_blocks(dst, src)` with a **runtime alias check**: fast SIMD path only when pointers provably don't overlap; otherwise fallback to scalar. In the real chunk-sort buffer parity, `dst == src` (in-place!), so the runtime check failed and the scalar path ran. GCC vectorized the C in-place loop directly.

**Change:** Split into two functions:
- `sort16_blocks(dst, src, blen)` for out-of-place,
- `sort16_blocks_inplace(p, blen)` for the single-pointer in-place case used by the real parity,
dispatch on `init == a`. Also outlined hot merge functions (`#[inline(never)]` on `merge_seq_to`, `merge64_vec`, `bitonic_merge64_inplace`) to match C's codegen/register pressure, and replaced `thread_local!` threshold with `AtomicUsize` (C `__thread` analog).

**Result (parity restored):**
- Block sort: C 2.220 ms vs Rust **2.232 ms**.
- Full merge 1M T5: C 0.939 ms vs Rust **0.951 ms**.
- Single-thread merge: C 4.09 ms vs Rust **3.97 ms**.
- 100k T5 merge: C 0.089 vs Rust **0.090 ms**.
- Per-chunk bubble: Rust equal/slightly faster (~750–820 ms vs C ~777–812 ms for 200k chunk); Rust's rolled kernel matched C's unroll-pragma kernel; manual Rust unrolls 2/4/8 were slower (spills).

**Other Rust-specific walls:** C `__attribute__((aligned(64)))` has no stable Rust function attribute; LLVM alignment flags didn't replicate; `rev4_lanes` compiled to two instructions instead of one `tbl` until explicit `vqtbl1q_u8`; `vextq_s32::<N>` const generics; `uint8x16x2_t` constructor; macro hygiene (`ev`/`hp` had to be passed into `do_step!`).

**Next wall:** Now an optimized Rust exists — but it's 1,731 lines of heavy code. Can we write a clean ~400-line version that keeps at least 90% of the performance?

> **Go deeper:** [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) (full Rust deep-dive, §9 codegen findings), [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 12 (compilers/disassembly); C-side attributes/`restrict` in [C_TECHNIQUES.md](C_TECHNIQUES.md).

---

## Chapter 14 — The clean rewrite: keeping the hotspot, simplifying everything else

**Goal:** a new self-contained Rust file (418 lines vs 1,731) that does the same job, is clean/readable, and preserves at least 90% of the performance.

**Design decisions and reasoning:**
- **Keep the hotspot fast:** bubble sort dominates wall time (~1 s vs ~1 ms merge). Keep the P=8 NEON kernel, but rewrite it as clean functions instead of macros (`bubble_step` + `bubble_kernel`); measured per-chunk speed equal/slightly better than the optimized version (tested clean vs C/Rust in-process).
- **Simplify threading:** use `std::thread::scope` with `split_at_mut` chunks instead of a persistent pool/FFI atomics; thread creation is negligible relative to 1 s. Per-chunk `Vec<i32>` scratch instead of `mmap`/`mallopt`/FFI.
- **Simplify merge sort:** safe-style bottom-up ping-pong merge sort with insertion base runs 32 and branchless pointer merge; 5 chunks sorted in scoped threads, then sequential pairwise run merges (no parallel merge tree, no NEON merge networks). First version merge ~19–21 ms at 1M. Optimizing only the merge loop with pointer-based branchless copy (still clean) brought 1M merge to **~13–16 ms** (100k ~1.2 ms).

**The trade-off, measured:**
- Bubble: clean ≈ optimized within **0–5%** (in-process runs ~1.39–1.53 s vs ~1.41–1.45 s under load; chunk ~750–820 ms equal).
- Merge: clean ~13–16 ms vs optimized ~1 ms (scalar merge vs NEON networks/8-wide streaming/pool).
- **End-to-end benchmark:** clean ~1.0 s + 0.013 s vs optimized ~0.96 s + 0.0013 s → within a few percent; **overall ≥90% (typically ~95–99%)**. The merge-stage gap costs only ~12 ms on a ~1 s run.

**Lesson:** performance requirements must specify the metric. If the requirement is overall benchmark wall time, preserving the dominant hotspot and simplifying the secondary stage yields 4× smaller, much cleaner code at ~99% overall performance. If per-stage merge performance must be ≥90% of the optimized 1 ms, you must keep most of the heavy NEON merge stack — which is why the optimized file exists separately.

> **Go deeper:** [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Lesson 12.5 (clean trade-offs), Lesson 15.2; Rust safe scoped threads/slices in [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) §2–3; Rust comparison table in §12.

---

## Chapter 15 — What the journey teaches

### The repeating pattern

Every wall followed the same rhythm:

1. **Measure** on fresh inputs, paired, with correctness checks.
2. **Locate the bottleneck category** (branch, dependency, issue width, memory layout, sync, hidden copy, compiler codegen).
3. **Apply the matching theory** (branchless/min-max, ILP/stride-2, chunking within a complexity contract, SIMD layout/shuffle minimization, cache alignment/conflicts, memory ordering, parity/avoid copies).
4. **Measure honestly**; reject improvements below threshold or that don't replicate.
5. **Log dead ends.** Most "obvious wins" (more fusion, more streams, unrolling, hand-written asm, wider bitonic, hugepages, pre-touching) were neutral or slower; knowing the roofline told us when to stop.

### The non-technical walls (just as important)

- **Noise:** shared VM varied times 2× → paired/interleaved/in-process harnesses, medians/ratios, fresh data.
- **Timing integrity:** rejected gains that moved setup outside the timer.
- **Complexity contract:** fixed chunk count for bubble prevented "optimizing" into a different algorithm.
- **Measurement bugs:** dead-code-eliminated microbenchmarks; fixed-dataset reuse; L1-hot vs full-cache mismatches.
- **Concurrency bugs:** pool race fixed with epoch barrier + TSan/stress.
- **Agent/API failures:** salvage workspace candidates and verify them independently.
- **Language/compiler surprises:** Rust/LLVM in-place alias-check fallback; function layout/alignment sensitivity; macros hygiene; TLS vs atomics.

### Final scoreboard

| Metric (1M, 5 threads, fresh inputs, quiet-ish conditions) | Original | Final optimized (C/Rust) | Clean Rust |
|---|---:|---:|---:|
| Bubble sort | 939.360 s | ~0.96–1.03 s (~930–950× faster) | within 0–5% of optimized |
| Merge sort | 60.409 ms | ~1.2–1.4 ms (~45× faster) | ~13–16 ms |
| Ratio merge vs bubble | ~15,500× | ~800–1000× | ~80–120× (bubble dominates) |
| Code size (Rust) | — | ~1,731 lines | ~418 lines |

### Where to go next

- Learn the theory systematically: [OPTIMIZATIONS.md](OPTIMIZATIONS.md) Parts I–IV and labs.
- Master the Rust side: [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md).
- Master the C side: [C_TECHNIQUES.md](C_TECHNIQUES.md).
- Build/run: [README.md](README.md).
- Try your own walls: replace NEON with SVE/AVX2 (portability lesson), add profiling with `perf` (Lesson 5), improve the clean merge with parallel top-level merges (Lab 10), or write a pointer-chasing latency/cache-geometry microbenchmark to quantify the cache effects seen in Chapter 5.
