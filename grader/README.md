# Submission Grader

A local grading harness written in Rust for your own Rust solutions to **all 292 problems** in this repo (100 Hard + 192 Easy/Medium ladder). You write solutions in a separate `submissions/` folder; the grader compiles each one against hidden tests derived from the reference suite, measures runtime, checks targets, and gives hints for improvement.

> **How it works internally / implementation details:** see [`IMPLEMENTATION.md`](IMPLEMENTATION.md).

## Quick start

```bash
# 1. Create skeletons in submissions/ (all 292, or filter)
./grader/grade init --track easy_medium
./grader/grade init --track hard
./grader/grade init --problem 42          # just one (number/id/stem)
./grader/grade init --problem p0004_median_of_two_sorted_arrays

# 2. Edit your submission(s) under submissions/
#    (replace `todo!()` bodies, keep names/signatures)

# 3. Grade
./grader/grade grade                      # all submitted problems
./grader/grade grade --track easy_medium  # one track
./grader/grade grade --problem 42         # one problem
./grader/grade grade --problem 1,146,42   # several
./grader/grade grade --all                # include not-submitted in report
./grader/grade grade --json               # machine-readable output
./grader/grade grade --jobs 4              # grade submissions in parallel

# Extra commands
./grader/grade list --track hard          # show [x] submitted status
./grader/grade hint 42                    # hint + target complexity + paths
./grader/grade dashboard                  # grade submitted files + progress dashboard
./grader/grade dashboard --track hard     # one track progress
./grader/grade dashboard --jobs 4 --json  # parallel JSON dashboard
./grader/grade selfcheck                  # sanity-check grader against reference solutions
./grader/grade --help                     # full CLI help
```

Set `GRADER_SUBMISSIONS=/some/dir` (or `--submissions DIR`) to use another submissions folder.

## Submission structure

```
submissions/
  hard/
    p0004_median_of_two_sorted_arrays.rs
    p0023_merge_k_sorted_lists.rs
    ...
  easy_medium/
    p0001_two_sum.rs
    p0146_lru_cache.rs
    ...
```

`init` copies the skeleton for each problem from `grader/templates/` into the right path. You can also write a file from scratch as long as the names/signatures match the template.

### Submission rules by problem kind

| Kind | Examples | What to submit |
|---|---|---|
| `hard` (`module`) | `hard/p0004_*` | The full skeleton file: required types/structs + `impl`/functions with bodies filled in. Do **not** include tests (hidden tests are compiled in a wrapper module alongside your file). |
| `easy_medium` (`function`) | `easy_medium/p0001_two_sum.rs` | Just the `pub fn ...` item (plus any `use`/private helpers you want). The grader splices it into the reference module and runs the module's test suite; other functions stay intact, so any failing test means your function is wrong. |
| `easy_medium` (`special` designs) | 146 LRU Cache, 155 MinStack, 173 BSTIterator, 208 Trie, 211 WordDictionary, 355 Twitter, 380 RandomizedSet | A self-contained implementation of the public type/API in the skeleton; private fields/helpers are up to you (use unique helper names; the harness provides `TreeNode` for 173). |

### Feedback details

- **Assertion attribution:** on failing tests, the grader maps the hidden-test panic line back to the exact harness assertion and prints `! assertion: ...` alongside left/right values.
- **Clippy idiom hints:** when `clippy-driver` is available, submissions are linted in metadata-only mode and warnings whose span falls inside your submitted lines are printed as `clippy: ...` (plus a hint). Compiler warnings remain separate.
- **Dashboard:** `dashboard` grades submitted files (default `--track all`, optional `--jobs N`, `--json`) and prints per-track submitted/progress bars, pass/target rates, and a "Needs attention" list.

## How grading works

For each submitted problem the grader builds a temporary harness in `rustc --test -O` mode:

- **Hard:** `mod solution { <your file> <extracted reference test module> }`.
- **Easy/Medium function:** the reference module (`leetcode/easy_medium/src/<module>.rs`) with the target `pub fn` replaced by your file; all module tests run (`crate::ListNode`/`TreeNode` helpers injected at top).
- **Special design:** `easy_medium/src/lib.rs` shared types + your file + dedicated hidden tests for the public API.

It compiles, runs tests (single-threaded), and reports:

| Check | Meaning |
|---|---|
| **Correctness** | all hidden tests pass (`tests_passed/tests_total`, failing test names + panic/assertion excerpts shown) |
| **Time target** | wall time of the test binary vs the problem's budget (Hard 1500 ms, Easy/Medium 750 ms) |
| **Target complexity** | displayed from the reference docs (e.g., `Time: O(log(min(m,n))), Space: O(1)`; Easy/Medium shows the pattern hint) |
| **Warnings** | compiler warnings counted and surfaced as polish hints |
| **Hints for improvement** | pattern hint + failure-type-specific advice (compile errors → check signatures/borrows; failed tests → edge cases / walkthroughs; slow → reduce work/allocations) |

Statuses: `PASS`, `FAIL`, `MISSING`, `COMPILE_ERROR`, `TIMEOUT`.

Example failure output includes: failing test names, assertion/panic line, pattern hint, target complexity, and next-step suggestion.

## Files & regeneration

- `manifest.json` — 292 problem entries: id, number, title, track, kind, module/function, template/tests paths, time budget, complexity target, hint.
- `templates/` — skeletons copied by `init` (Hard full skeletons with `todo!()` bodies; Easy/Medium function skeletons; special API stubs).
- `tests/` — hidden test fixtures for Hard (extracted from reference test modules) and special Easy/Medium design problems.
- `src/main.rs` (+ `Cargo.toml`) — grader CLI written in Rust (`serde`/`serde_json` for the manifest/report); `grade` is a small wrapper script that runs the Rust binary via Cargo.
- `tools/gen_rs/` — Rust generator using `syn`/`prettyplease` to produce Hard skeletons/tests + Easy/Medium function skeletons.
- `tools/build_manifest.py` — builds `manifest.json` and special templates/tests; maps all 192 ladder problems to functions via `EASY_MEDIUM_LADDER.md`.

To regenerate after adding/changing problems:

```bash
cargo run --quiet --manifest-path grader/tools/gen_rs/Cargo.toml -- .
python3 grader/tools/build_manifest.py
./grader/grade selfcheck
```

(`grader/tools/build_manifest.py` is only a repo-maintenance generator for fixtures/manifest; the grader itself is Rust.)

## Tips

- Work problem-by-problem: `./grader/grade init --problem 42`, attempt it **without** looking at `leetcode/src/` or `walkthroughs/`, then grade. Use `./grader/grade hint 42` if stuck after 15–20 minutes.
- After a PASS, ask: is it within target? Can I remove clones/warnings? Read the reference/walkthrough only after your solution passes.
- Use `./grader/grade grade --track hard --json > report.json` to track progress over time; log failures in `leetcode/POSTMORTEM.md`.
- The hidden tests come from the repo's own reference test suites, which are visible in `leetcode/src/` — self-discipline: solve first, then compare. For a stricter challenge, write your own extra tests in your submission file (they run too).
