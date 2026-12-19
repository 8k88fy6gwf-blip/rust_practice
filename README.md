# rust_practice

Rust practice repository: algorithms, Rust interview preparation, systems/performance projects, and an optimization course.

## Contents

- **`src/`** — small Rust exercises, including a generic quicksort implementation.
- **`ROADMAP.md`** — recommended end-to-end Rust proficiency roadmap (phases, weekly rhythm, specialization tracks, mastery rubric).
- **`leetcode/`** — 100 LeetCode Hard problems solved in std-only Rust (267 tests), plus an `easy_medium/` crate with 192 runnable Easy/Medium solutions/tests, and:
  - `HINTS.md` — hints, patterns, reuse notes, Rust twists, C/Python contrasts for all 100
  - `docs/` — deep dives on DP, graphs, monotonic/search structures, data-structure design, strings/tries/automata, bitmask/digit math, geometry/sweep, backtracking/greedy/games, Rust patterns
  - `EASY_MEDIUM_LADDER.md`, `PROGRESS_TRACKER.md`, `MOCK_SETS.md` — topic ladder, spaced-repetition tracker, timed mock sets
  - `FLASHCARDS.md`, `SCORECARDS.md`, `POSTMORTEM.md` — active recall deck, mock rubrics, mistake log templates
  - `walkthroughs/` — full solution walkthroughs for 30 core problems
  - `CROSS_LANGUAGE.md` — side-by-side C/Python/Rust implementations for 10 problems
- **`interview/`** — Rust interview course: `RUST_LANGUAGE_GUIDE.md`, 65-question `QUESTIONS.md`, `EXERCISES.md`, and runnable examples/tests (`src/`, 27 tests).
- **`projects/`** — portfolio projects: `task-cli` (std-only CLI + library), `tokio-service` (async Tokio key-value HTTP service), and `web-api` (Axum + Serde JSON task API), all with tests.
- **`tools/quiz_cli/`** — std-only interactive quiz/flashcard/mock drill runner over the Q&A and flashcard banks.
- **`grader/` + `submissions/`** — local grader for all 292 problems: write solutions in `submissions/`, run `python3 grader/grade.py grade` for hidden-test correctness, time-budget/complexity targets, and improvement hints.
- **`sort-bench/`** — a parallel sorting benchmark (bubble sort vs merge sort) in C and Rust, with the optimization course (`JOURNEY.md`, `OPTIMIZATIONS.md`, `RUST_TECHNIQUES.md`, `C_TECHNIQUES.md`, `README.md`).
- **`scripts/check_docs.py`** — documentation/link consistency validator.
- **`.github/workflows/ci.yml`** — CI running docs checks, fmt, clippy, and tests for every crate (including easy_medium, web-api, quiz_cli).

## Quick start

```bash
# LeetCode crate
cd leetcode && cargo test

# Easy/Medium ladder solutions
cd leetcode/easy_medium && cargo test

# Rust interview examples + quiz runner
cd interview && cargo test
cd tools/quiz_cli && cargo test

# Projects
cd projects/task-cli && cargo test
cd projects/tokio-service && cargo test
cd projects/web-api && cargo test

# Sort benchmark (ARM64 Linux/NEON)
cd sort-bench
python3 generate.py -n 1000000 -o numbers.bin
./run_parallel_rs.sh 1000000 5

# Grade your own submissions
python3 grader/grade.py init --track easy_medium   # copies skeletons to submissions/
python3 grader/grade.py grade --problem 1          # compile + test + hints
python3 grader/grade.py selfcheck                  # verify grader works

# Docs check (from repo root)
python3 scripts/check_docs.py
```

See each folder's `README.md` for details and learning paths.
