# Parallel Bubble vs Merge Sort — A Performance Engineering Course

A complete, hands-on course in **CPU, software, and hardware optimization**, built around one concrete engineering story:

> Start with a sequential C benchmark that takes **939 seconds** to bubble-sort 1,000,000 integers and **60 milliseconds** to merge-sort them. Through branchless programming, SIMD, cache-aware layout, parallel chunking, merge networks, lock-free work distribution, and careful benchmarking, bring the bubble sort down to **~1 second** and the merge sort down to **~1.3 milliseconds** — then port it to Rust, and finally write a clean 418-line Rust version that keeps nearly all of the end-to-end speed.

Everything in this repository is real, measured code. The companion documents turn that work into a structured course.

> **New here? Start with the story.** [JOURNEY.md](JOURNEY.md) walks through the entire optimization chronologically — every roadblock, theory, experiment, dead end, and result — from 939 s to ~1 s. Use [OPTIMIZATIONS.md](OPTIMIZATIONS.md) as the structured course/reference, and [RUST_TECHNIQUES.md](RUST_TECHNIQUES.md) / [C_TECHNIQUES.md](C_TECHNIQUES.md) for language-specific deep dives.

---

## 1. Quick start

**Requirements:** ARM64 Linux with NEON (the optimized C and Rust kernels use `<arm_neon.h>` / `std::arch::aarch64`), GCC, Rust (stable is enough), Python 3. On the machine used for development: 5 vCPUs, GCC 15.2, Rust 1.102, Python 3.14.

```bash
# 1. Generate 1,000,000 random int32 numbers (4 MB binary file)
python3 generate.py -n 1000000 -o numbers.bin

# 2. Original sequential baseline (warning: the 1M bubble sort takes ~15 minutes!)
gcc -O3 -march=native -pthread -o sort sort.c
./sort numbers.bin

# 3. Optimized parallel C implementation
gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra -o sort_parallel sort_parallel.c
./sort_parallel numbers.bin 5

# 4. Optimized Rust port (same algorithms, same output format)
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o sort_parallel_rs sort_parallel.rs
./sort_parallel_rs numbers.bin 5

# 5. Clean/simple Rust variant (~420 lines, same CLI)
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o sort_parallel_simple_rs sort_parallel_simple.rs
./sort_parallel_simple_rs numbers.bin 5

# 6. Readable mirrors (identical optimized code; formatted + sectioned + commented)
gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra \
    -o sort_parallel_readable sort_parallel_readable.c
./sort_parallel_readable numbers.bin 5
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o sort_parallel_readable_rs sort_parallel_readable.rs
./sort_parallel_readable_rs numbers.bin 5
```

Or use the wrappers: `./run.sh`, `./run_parallel.sh`, `./run_parallel_rs.sh`, `./run_parallel_simple_rs.sh`, `./run_parallel_readable.sh`, `./run_parallel_readable_rs.sh`.

### Expected output shape

```
Loaded 1000000 numbers from numbers.bin, using 5 threads (5 CPUs visible)
Parallel merge sort  (5 threads):      0.001 s (1.234 ms)  [sorted OK]
Parallel bubble sort (5 threads):      0.989 s (988.836 ms)  [sorted OK]

Summary for 1000000 numbers (threads: 5)
  Bubble sort:      0.989 s (988.836 ms)  [sorted OK]
  Merge sort:       0.001 s (1.234 ms)  [sorted OK]
  Outputs match: yes
  Merge sort is 801x faster
```

> **Timing note.** The benchmark runs on a shared VM; absolute numbers fluctuate with other workloads. Always use interleaved A/B comparisons and repeated runs (see Lesson 4 in `OPTIMIZATIONS.md`). Quick checks: 100k inputs finish in milliseconds and are ideal for iteration.

---

## 2. Repository map

| File | Role |
|---|---|
| `generate.py` | Python random-int32 binary generator (`-n`, `-o`, `--seed`, `--max`) |
| `sort.c` | Original sequential baseline (bubble + merge) |
| `sort_parallel.c` | Optimized C implementation: NEON P=8 bubble kernel, parallel merge networks, persistent work pool |
| `sort_parallel.rs` | Faithful Rust port of the optimized C implementation (~1,731 lines) |
| `sort_parallel_simple.rs` | Clean, readable Rust rewrite (~418 lines) preserving overall benchmark performance |
| `sort_parallel_readable.c` | Human-readable companion to `sort_parallel.c`: same algorithms/kernels, clang-formatted, sectioned with function docs and small comments (~1,700 lines) |
| `sort_parallel_readable.rs` | Human-readable companion to `sort_parallel.rs`: same code, rustfmt-formatted, sectioned with docs/comments (~2,200 lines) |
| `run*.sh` | One-command build/run scripts |
| `JOURNEY.md` | **The narrative journey**: chronological chapters — wall → evidence → theory → change → result → dead ends → next wall — from the 939 s baseline to ~1 s, through NEON kernels, concurrency bugs, measurement crises, the Rust port, and the clean rewrite |
| `OPTIMIZATIONS.md` | **Main course**: CPU/hardware/software optimization from first principles, with diagrams, profiling, labs, quiz, cheat sheets, answer keys |
| `RUST_TECHNIQUES.md` | Rust-specific companion: ownership, `unsafe`, atomics, FFI, macros, intrinsics, LLVM findings |
| `C_TECHNIQUES.md` | C-specific companion: `restrict`, GNU attributes/pragmas, pthreads, C11 atomics, inline asm, FFI/system calls |
| `numbers.bin` | Sample 1M-element input (generated; ignored by git) |

Compiled binaries and `.bin` inputs are deliberately left out of version control; see `.gitignore`.

---

## 3. Reading path

```text
                        ┌──────────────────────────────┐
                        │  README.md (you are here)    │
                        │  quickstart · syllabus · map │
                        └──────────────┬───────────────┘
                                       │
          ┌────────────────────────────┼────────────────────────────┐
          ▼                            ▼                            ▼
┌───────────────────┐      ┌────────────────────────┐    ┌───────────────────┐
│ JOURNEY.md        │      │ OPTIMIZATIONS.md       │    │ RUST/C_TECHNIQUES │
│ Narrative story:  │◄────►│ Structured course:     │◄──►│ Language deep-    │
│ walls → theory →  │      │ theory, diagrams,      │    │ dives for both    │
│ fix → next wall   │      │ labs, quiz, cheat sheet│    │ implementations   │
└─────────┬─────────┘      └────────────────────────┘    └───────────────────┘
          │
          ▼
   labs in the code: generate.py, sort.c, sort_parallel.c,
   sort_parallel.rs, sort_parallel_simple.rs
```

**Suggested study plan**

0. **Prefer stories to lectures?** Read **`JOURNEY.md`** first (or in parallel with `OPTIMIZATIONS.md`): it follows the actual timeline and explains why each technique was needed just when the previous one hit a wall.
1. **Start with `OPTIMIZATIONS.md` Lessons 0–4** while running the baseline and quick experiments. Do Lab 0–2.
2. Read **Lessons 5–8** (sorting theory, parallelism, branchless/ILP) with the simple Rust or C code open. Do Lab 3.
3. Read **Lessons 9–11** (SIMD, bubble kernel story, merge kernel story, compilers) with disassembly and microbenchmarks. Do Labs 4–7.
4. Read **Lessons 12–15** (profiling/counters, portability, robustness, full campaign, remaining ideas). Do Labs 8–10.
5. Read **`RUST_TECHNIQUES.md`** to understand every Rust construct used; do its exercises.
6. Read **`C_TECHNIQUES.md`** to see the C-side equivalents and system interfaces.
7. Finish the quiz and review the cheat sheet and answer keys.

---

## 4. Suggested syllabus (6 modules)

| Module | Theme | Lessons (in `OPTIMIZATIONS.md`) | Code focus | Est. study time |
|---|---|---|---|---|
| 1 | Measurement & performance thinking | 1, 4 | `generate.py`, `sort.c`, run scripts | 2–3 h |
| 2 | CPU microarchitecture & memory | 2, 3 | small C/Rust micro-experiments | 3–4 h |
| 3 | Sorting theory & parallel patterns | 5, 6, 7 | `sort_parallel.c` / `.rs` / simple | 3–4 h |
| 4 | SIMD & kernel engineering | 8, 9, 10 | `sort_parallel.c`/`.rs` kernels, `sort_parallel_simple.rs` | 5–6 h |
| 5 | Compilers, profiling, portability, robustness | 11, 12, 13 | `objdump`, `perf`, sanitizers | 3–4 h |
| 6 | Campaign, methodology, capstone | 14, 15 | full benchmark suite & labs | 4–5 h |

### Assessment rubric (for self-study or teaching)

| Criterion | Weight | Evidence |
|---|---|---|
| Understanding of theory (pipeline, caches, SIMD, complexity, memory ordering) | 30% | Quiz + short written explanations |
| Experimental rigor (paired A/B, fresh inputs, statistics, timing integrity) | 25% | Lab reports with medians/paired ratios and methodology audit |
| Kernel engineering (branchless, SIMD, cache layout, correct codegen reading) | 25% | Labs 4–7 results and assembly explanations |
| Parallel correctness (scoped threads/pool, barriers, stress tests/TSan) | 10% | Lab 6, correctness checks |
| Communication & trade-off judgment | 10% | Clean-vs-optimized trade-off write-up, final lab report |

---

## 5. Environment and reproducibility

- **Fresh inputs:** never trust a benchmark that reuses one fixed random file. Every A/B round in the course protocol regenerates a new random input (`generate.py --seed N`) and compares both binaries on that same file.
- **Timing integrity:** every allocation, page fault, sync, and copy required by a sort call stays inside the timed region for both baseline and candidate; only the shared worker-pool setup in the optimized CLI is done before the timer (a convention preserved across versions).
- **Noise:** the development VM was shared and noisy (other workloads observed). Use interleaved paired runs, medians/ratios, and in-process repeated-call harnesses for sub-millisecond kernels. If you run these labs, note your CPU model, core count, compiler versions, and observed variance.
- **Correctness:** every version is verified for sorted output, identical bubble/merge results, and edge cases (`n = 0, 1, 2, 3, …`, odd/tiny sizes, duplicates, sorted/reverse, `INT32_MIN/MAX`, threads 1–5). Agent verification suites additionally checked multiset equality against `qsort` and ran ThreadSanitizer/stress loops.
- **Why ARM64-specific code?** The optimized kernels use NEON intrinsics for the P=8 bubble layout, sorting networks, bitonic merges, and 8-wide streaming merge. The concepts translate directly to x86 AVX2/AVX-512 and ARM SVE; see the portability lesson in `OPTIMIZATIONS.md`.

---

## 6. What makes this case study interesting

- **Bubble sort cannot be made asymptotically fast** under the stated rules — it stays Θ(n²) with 5 fixed chunks — so improving it 900× requires nearly every constant-factor tool: branchless code, ILP, SIMD, cache layout, parallel chunking, and merge-of-runs.
- **Merge sort can get close to the hardware limit** once ping-pong buffers, sorting networks, an 8-wide streaming vector merge, merge-path parallel splitting, and a persistent work pool are combined.
- **Rust vs C** exposes real compiler/codegen differences (alias checks, inlining, TLS, function placement) even when the algorithms and intrinsics are identical.
- **Clean vs optimized** demonstrates engineering trade-offs: a simple 418-line implementation preserves overall runtime because the quadratic hotspot is kept fast, while a secondary stage (merge) trades per-stage speed for clarity.

Enjoy the course — and measure everything!
