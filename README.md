# rust_practice

Rust practice code and experiments.

## Contents

- `src/` — small Rust exercises, including a generic quicksort implementation.
- `leetcode/` — 100 LeetCode Hard problems solved in std-only Rust, each with tests, plus `HINTS.md` (hints, strategies, C/Python contrasts) and `docs/` deep dives on the underlying theory with Rust twists.
- `sort-bench/` — a parallel sorting benchmark (bubble sort vs merge sort) with:
  - `generate.py` — random int32 input generator
  - `sort.c` — original sequential C baseline
  - `sort_parallel.c` — optimized ARM64 NEON C implementation
  - `sort_parallel.rs` — optimized Rust port
  - `sort_parallel_simple.rs` — clean, simple Rust version
  - `README.md` — quick start and repo guide for `sort-bench`
  - `JOURNEY.md` — chronological optimization story
  - `OPTIMIZATIONS.md` — optimization course
  - `RUST_TECHNIQUES.md` / `C_TECHNIQUES.md` — language-specific notes

## Quick start (sort-bench)

```bash
cd sort-bench
python3 generate.py -n 1000000 -o numbers.bin
./run_parallel_rs.sh 1000000 5
```

See [sort-bench/README.md](sort-bench/README.md) for build commands for all versions, learning paths, and documentation links.
