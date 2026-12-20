# Grader Implementation Details

This document explains how the Rust submission grader works internally: its data model, harness generation, compilation/test execution, scoring/hints, selfcheck, and generator tooling. For user instructions see [`README.md`](README.md).

---

## 1. Purpose & design constraints

The grader must:

1. Let a learner write solutions in a **separate `submissions/` tree** without touching reference code.
2. Grade **every problem** in the repo: 100 LeetCode Hard (`leetcode/src/`) and 192 Easy/Medium ladder problems (`leetcode/easy_medium/src/`).
3. Report **correctness**, whether **time/complexity targets** are met, and **small improvement hints**.
4. Run entirely locally with a single Rust toolchain (`rustc` + `cargo`), without needing Docker, Python for grading, or network access at grade time (only Cargo dependency fetch/build on first use; dependencies: `serde`, `serde_json`).
5. Keep the reference implementations/tests untouched and leverage them as the hidden-test source of truth.

The grader CLI itself is written in Rust (`grader/src/main.rs`, single binary via `cargo run --quiet --manifest-path grader/Cargo.toml -- ...` or the `./grader/grade` wrapper script). Python remains only in repo-maintenance generators (`grader/tools/build_manifest.py`) and the sorting benchmark `generate.py`.

---

## 2. Layout

```text
grader/
  Cargo.toml / Cargo.lock      Rust binary crate (serde + serde_json)
  src/main.rs                  Entire grader CLI (~1,150 lines, no unsafe)
  grade                        Bash wrapper: cargo run --quiet --manifest-path grader/Cargo.toml -- "$@"
  manifest.json                Metadata for all 292 problems (generated, committed)
  templates/                   Skeletons copied into submissions/ by `init`
    hard/<stem>.rs             100 full skeletons (types + signatures, todo!() bodies)
    easy_medium/<module>/<fn>.rs  184 single-function skeletons
    easy_medium/special/<num>_<slug>.rs  7 API-style design skeletons (146/155/173/208/211/355/380)
  tests/
    hard/<stem>.rs             100 hidden test modules extracted from reference files
    easy_medium/special/<num>_<slug>.rs  7 hidden design tests
  tools/
    gen_rs/                    Rust generator (syn + prettyplease) for hard/easy templates + hard tests
    build_manifest.py          Builds manifest.json + special templates/tests
    hard_list.tsv              Generated list of hard stems/titles fed to build_manifest.py
submissions/
  README.md                    User guide / structure
  hard/... easy_medium/...     User-created by `init`; solutions live here
```

The wrapper changes directory to the repo root, so relative paths in examples work regardless of the caller's cwd. The binary determines the repo root from compile-time `CARGO_MANIFEST_DIR` (`<repo>/grader` → parent), so `cargo run` or a built binary works from anywhere.

`submissions/` path can be overridden by `--submissions DIR` or `GRADER_SUBMISSIONS` (used by `selfcheck` and tests to avoid polluting the real folder).

---

## 3. Manifest schema

`manifest.json` contains `{"problems": [...]}` where every `Problem` deserializes into:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identifier, e.g. `hard/p0004_median_of_two_sorted_arrays`, `easy_medium/p0001_two_sum` |
| `track` | string | `hard` or `easy_medium` |
| `number` | integer | LeetCode number |
| `title` | string | Display title |
| `level` | string? | `Easy`/`Medium`/`Hard` (easy_medium only) |
| `kind` | string | `module` (Hard file), `function` (ladder function spliced into reference module), `special` (self-contained design API) |
| `module` / `function` | string? | Reference module and function name for `kind=function` |
| `submission` | string | Relative path under `submissions/` |
| `template` | string | Relative path under `grader/` for the skeleton |
| `tests` | string? | Relative hidden test fixture (Hard + special) |
| `time_limit_ms` | integer | Runtime budget for the test binary (Hard 1500 ms, easy/medium 750 ms) |
| `target_complexity` | string | Shown to user; for Hard extracted from reference `//! Time:` doc line, otherwise pattern guidance |
| `hint` | string | Pattern + hint (Hard: from `HINTS.md` Pattern/Hints/Rust twist; Easy/Medium: ladder "Pattern to notice" column) |

Everything after the manifest is generic: `init`, `list`, `hint`, `grade` operate purely on these fields.

---

## 4. End-to-end grading pipeline

```text
              ┌───────────────┐
 user file →  │ read submission│
              └──────┬────────┘
                     ▼
          ┌──────────────────────┐   kind == module:   mod solution { user + hidden tests }
          │ build_harness(kind)  │   kind == function: lib types + mod reference { user fn spliced }
          └──────────┬───────────┘   kind == special:  lib types + user + hidden API tests
                     ▼
          ┌──────────────────────┐
          │ rustc --edition 2021 │   temp dir, 90s timeout
          │ -O --test harness.rs │   stdout/stderr drained by reader threads
          └──────────┬───────────┘
                     ▼
          ┌──────────────────────┐
          │ run test binary      │   --test-threads=1, timeout max(5s, 3×budget)
          │ parse `test ... ok`  │   measure wall time with Instant
          └──────────┬───────────┘
                     ▼
          ┌──────────────────────┐
          │ classify + hints     │   PASS/FAIL/COMPILE_ERROR/TIMEOUT/MISSING
          └──────────────────────┘   + compiler warnings + target check
```

### 4.1 Submission kinds

#### `module` — 100 Hard problems

Every Hard reference file is self-contained (types, `Solution`/classes, and its own `#[cfg(test)] mod tests`). During spec generation, the tests module is extracted to `grader/tests/hard/<stem>.rs`. At grade time the harness is:

```rust
#![allow(dead_code, unused_imports, ...)]
mod solution {
    <user submission>
    <hidden tests module `#[cfg(test)] mod tests { use super::*; ... }`>
}
fn main() {}
```

The hidden tests live inside `mod solution` so `use super::*;` resolves to the user's types (`Solution`, `ListNode`, `TreeNode`, etc.) exactly as in the original file. If the user's file still contains its own tests, duplicate `mod tests` would be a compile error; the skeleton strips tests and the README tells users not to add them (though extra inline `#[test]`s inside their own module would actually also run).

#### `function` — 184 Easy/Medium ladder functions

Reference modules (`leetcode/easy_medium/src/<module>.rs`) contain many functions plus one `#[cfg(test)] mod tests`. The user submission is a single function (plus optional imports/private helpers). The grader:

1. Reads the reference module source.
2. Locates top-level `pub fn <name>` (handles optional lifetime/generic `<...>`).
3. Replaces the span from the start of `pub fn` through the matching closing brace with the user's file contents.
4. Builds a standalone harness: shared `ListNode`/`TreeNode` definitions from `easy_medium/src/lib.rs` (with `pub mod ...;` lines removed) at harness root, then `mod <module> { <modified module source> }`.

Why this design?
- The module's existing `use crate::ListNode;`/`TreeNode` imports resolve against the injected shared types.
- All other reference functions remain available, so grouped module tests (which sometimes call helper functions) compile and run.
- Only the target function changed, so **any failing module test indicates the submitted function is wrong**; the report still shows the failing test name and panic/assertion excerpt.
- No extra hidden-test files are needed for the 184 function problems.

**Brace matcher:** `match_brace(&[u8], open_idx)` scans byte-wise, tracking depth while skipping `//` line comments, `/* ... */` block comments, `"..."` strings with escapes, and `'x'`/`'\n'` char literals (distinguished from lifetimes `'a` by looking for a closing quote at +2/+3). This safely replaces function bodies even when they contain braces inside strings/macros.

#### `special` — 7 API-design problems (146, 155, 173, 208, 211, 355, 380)

Design problems have structs with internal fields/helpers and are better tested through their public API only. The grader compiles:

```rust
<shared ListNode/TreeNode definitions from easy_medium lib.rs>
<user submission (self-contained struct + impl)>
<hidden API tests: #[cfg(test)] mod tests { use super::*; ... }>
```

Skeletons show only the required public struct and method signatures; internal fields/helper types are chosen by the user. `BSTIterator` tests need `TreeNode`; it is injected by the shared types block.

### 4.2 Process execution & timeouts

`run_with_timeout(Command, Duration)` in `main.rs`:

- Configures piped stdout/stderr.
- Spawns the child and **immediately takes the pipes into two reader threads** (`read_to_end`), avoiding pipe-buffer deadlocks if a child writes lots of output.
- Polls `child.try_wait()` every 5 ms; if the deadline passes, calls `kill()` + `wait()`, marks `timed_out = true`.
- Joins reader threads and returns lossy-UTF-8 `stdout`/`stderr` plus exit code.

Compile step: `rustc --edition 2021 -O --test harness.rs -o tests_bin` with a 90 s timeout. `-O` is used so hidden/performance tests aren't distorted by debug-mode slowness (and to match the reference timing expectations). The harness only allows structural warnings (`dead_code`, `unreachable_code`, `unused_braces`), so real user-code warnings such as unused variables/mut/imports surface as polish hints (with the first two warning messages printed on PASS). Exit code ≠ 0 yields `COMPILE_ERROR` with up to 8 `error` lines plus their `-->` source locations.

Run step: `tests_bin --test-threads=1`, timeout `max(5s, 3 × time_limit_ms)`, wall time measured with `Instant` around the process. Single-threaded avoids parallel test scheduling noise and makes timing reproducible.

Temp dirs: `make_temp_dir("rust_grade")` under `std::env::temp_dir()` using process id + `AtomicU64` counter + nanos timestamp; retries on `AlreadyExists`; cleaned with `remove_dir_all` after each grade (including compile failures).

### 4.3 Parsing test output

Rust's test harness prints lines like:

```text
test tests::examples ... ok
test tests::edge_cases ... FAILED
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Parsing matches `strip_prefix("test ")` + `split_once(" ... ")`; suffix `ok` increments passed/total, `FAILED` records the test name. `test result:` doesn't start with `test ` + ` ... ` so is ignored. Failure details are extracted from lines containing `panicked at`, `assertion`, `left:`, `right:`.

Correctness = exit code 0 AND `passed > 0` AND `passed == total`.

Target check = correctness AND elapsed_ms ≤ `time_limit_ms`.

Status mapping:

| Status | Condition |
|---|---|
| `MISSING` | submission file absent |
| `COMPILE_ERROR` / `COMPILE_TIMEOUT` | rustc failed / exceeded 90 s |
| `FAIL` | compiled, but any test failed |
| `TIMEOUT` | test binary exceeded runtime timeout |
| `PASS` | all tests pass (target may still be missed) |
| `HARNESS_ERROR` | grader could not read/build/run (e.g., bad path/dir) |

### 4.4 Hints, assertion attribution, Clippy & dashboard

- `build_harness` also returns the inclusive 1-based line range occupied by the
  user's submission inside the generated harness. For `function` problems the
  prefix length (allow attribute, shared types, module header, reference code
  before the replaced function) is counted to map harness lines back to the
  submission.
- On failing tests, panic lines mentioning `harness.rs:<line>` are resolved
  against the in-memory harness text and printed as `assertion: <source line>`.
- After a successful compile, the grader runs `clippy-driver --edition 2021
  --test --emit=metadata` (metadata only, no codegen) with a 25 s timeout. Lint
  warnings whose span line falls inside the stored user range are deduplicated
  against rustc warnings and reported as `clippy_suggestions` (up to 4; first
  two printed). If `clippy-driver` is missing or fails, hints are silently
  skipped. The shared `easy_medium` harness keeps its crate-level clippy allows,
  so those specific lints remain suppressed there.
- `GradeResult` serializes `clippy_suggestions` alongside warnings/details/hints.
- `dashboard` reuses the parallel `grade_many` scheduler for submitted files
  only, aggregates per-track counts (submitted/total, graded, passed, needs
  work, compile errors, targets met), renders fixed-width progress bars, and
  supports `--track`, `--jobs N`, and `--json` (tracks + pass/target rates +
  full results).

### 4.4b Hints & target feedback

`finalize_hints` appends, in priority order:

1. Manifest `hint` (pattern + concise approach/Rust twist for Hard; ladder pattern for Easy/Medium).
2. `Target: <target_complexity>` line.
3. Status-specific advice:
   - compile errors → check signatures/types/borrows, links to `RUST_LANGUAGE_GUIDE.md`/`rust_patterns.md`
   - failed tests → edge cases (empty/single/duplicates/overflow/tie-breaking), walkthrough/deep-dive pointers
   - PASS but over budget → reduce asymptotic work/allocations/clones
   - compiler warnings → clean up N warnings
4. `print_result` shows up to 10 detail lines, up to 3 hints on non-PASS, and a check mark on PASS+target met.

`--json` serializes `Vec<GradeResult>` via `serde_json`, suitable for progress tracking/scripts.

### 4.5 CLI argument handling

`main` strips global options `--submissions` / `--rustc` (supporting `--opt value` and `--opt=value`) from anywhere, handles `--help`/`-h`/`help`, then dispatches on the first positional command (`init`, `list`, `hint`, `grade`, `selfcheck`). Per-command loop uses `take_opt` returning `Option<Option<String>>` (`Some(None)` = flag missing value; `Some(Some(v))` = value; `None` = not this option). Comma-separated `--problem` selects multiple, with exact matching on id, submission stem, number, or `p0001`-style padded number, falling back to substring matches on id/title; problem matching respects an explicit `--track`. Invalid tracks, unknown problem filters, and malformed `--jobs` values exit with code 2/1 and a clear message instead of silently doing nothing.

`grade --jobs N` grades up to `N` submissions concurrently with `std::thread::scope`, an `AtomicUsize` work counter, and a `Mutex<Vec<Option<GradeResult>>>` indexed by submission position so JSON/summary order stays stable. Results are printed under a print mutex; default `--jobs 1` keeps timing quiet and deterministic.

Default `init/list/hint` track is `all`; `grade` with no `--problem`/`--all` grades only submissions that exist in the selected track.

### 4.6 Unit tests

`grader/src/main.rs` includes a `#[cfg(test)] mod tests` suite (run with `cargo test` inside `grader/`) covering:
- brace matching with nested blocks, strings, comments, char literals, escapes, and lifetimes;
- function span discovery with generics (`pub fn f<'a>(...)`);
- function replacement preserving the surrounding module;
- problem matching/selection across tracks; and
- `run_with_timeout` success output capture + timeout kill behavior.

---

## 5. Generator tooling (`grader/tools/`)

### 5.1 `gen_rs` — Rust AST generator (`syn`, `prettyplease`, `quote`, `proc-macro2`)

Run with:

```bash
cargo run --quiet --manifest-path grader/tools/gen_rs/Cargo.toml -- .
```

For each `leetcode/src/p*.rs`:

1. Captures the first `//!` doc line as the title.
2. Removes all `//!`/`///` doc lines (so the approach/complexity explanation isn't leaked in the skeleton) and parses with `syn`.
3. Extracts the `mod tests` item and pretty-prints it to `grader/tests/hard/<stem>.rs`.
4. On a clone of the AST, recursively replaces every function body (`Item::Fn`, `ImplItem::Fn`, nested modules) with `todo!()`; prints via `prettyplease`; prepends a header telling the user where to submit and which command to run.
5. Writes `grader/tools/hard_list.tsv` (stem + title) for the manifest builder.

For each `leetcode/easy_medium/src/<module>.rs`: parses the file, finds every public top-level function, replaces its body with `todo!()`, and emits `grader/templates/easy_medium/<module>/<fn>.rs`. Non-function modules (`design.rs`) have empty function dirs; design problems are handled by the Python builder.

Why `syn`: robust Rust parsing (nested braces, macros, attributes) without maintaining a custom Rust parser; `prettyplease` emits stable formatted code. The generated fixtures are committed so users do not need this tool to grade.

### 5.2 `build_manifest.py` — metadata + special fixtures

Maps all 192 ladder problems to functions/designs:

- Reads `EASY_MEDIUM_LADDER.md` rows `(number, title, level, pattern)`.
- Hardcodes ordered number lists per module (`NUMBERS`) and pairs them positionally with `pub fn` names parsed from the reference module. The script errors if counts or ladder coverage diverge (must be 192 and match the ladder exactly).
- Writes special templates (`146 LruCache`, `155 MinStack`, `173 BSTIterator`, `208 Trie`, `211 WordDictionary`, `355 Twitter`, `380 RandomizedSet`) and their dedicated hidden API tests under `grader/templates/easy_medium/special/` and `grader/tests/easy_medium/special/`.
- For Hard: parses `HINTS.md` entries by file stem (`Pattern`/`Hints`/`Rust twist`), extracts the first `//! ... Time:` doc line as `target_complexity`, assigns submission/template/tests paths, 1500 ms budget.
- For Easy/Medium: computes slug from ladder title (`p0001_two_sum.rs`), template path, module/function (or special), 750 ms budget, hint `Pattern: <pattern> ...`.
- Writes `grader/manifest.json`.

### 5.3 Selfcheck

`./grader/grade selfcheck` verifies the whole pipeline end-to-end against reference solutions without touching `submissions/` (uses a temp directory):

- Easy/Medium function (`1`, `98`): extracts the reference `pub fn` span using the same `find_function_span` parser.
- Special designs (`146`, `173`): embedded reference implementations.
- Hard (`4`, `42`): reference file with the trailing `#[cfg(test)] mod tests` block stripped.
- Each must report `PASS`.

During development all **292** generated fixtures were also compile-checked (`template + hidden tests`) with `rustc --test`, covering `syn`/`prettyplease` round-tripping of every Hard test module and the special harnesses.

---

## 6. Error handling, limitations & safety

- **Arbitrary code execution:** grading compiles and runs the user's Rust code on the local machine with the user's permissions. Only grade code you trust (or run the grader in a sandbox/container). Rust's test harness runs `#[test]` functions; user code could contain malicious side effects (e.g., file deletion, network) — the grader does not sandbox it.
- **Hidden tests are not truly hidden:** fixtures are derived from the repo's public reference tests (`leetcode/src/`, `easy_medium/src/`) which are visible to the learner. This is a study tool; the discipline is to attempt before reading references.
- **Easy/Medium attribution granularity:** because the reference module test suite runs as a whole, a failing test reports the module test name (e.g., `arrays::tests::hash_two_pointers`) rather than the individual assertion's problem. Since only the target function is replaced, pass/fail still accurately reflects that function; grouping tests by module kept the harness simple and preserved all existing edge-case assertions.
- **Timing noise:** the budget check uses total wall time of the test binary (mostly µs for most tests). On a heavily loaded machine a borderline pass could exceed budget; budgets are generous (750/1500 ms) to tolerate jitter while still catching exponential brute force on larger hidden cases if present.
- **Compiler version differences:** `rustc --edition 2021 -O` is used; warnings may differ across Rust versions, but warnings are informational only.
- **Compile timeout** 90 s protects against pathological macro/type recursion; **run timeout** protects against infinite loops (status `TIMEOUT`).
- **Temp directory cleanup:** performed on every path after creation; failures there are ignored (`let _ = remove_dir_all`).
- **No unsafe code in grader:** all process/temp/file handling uses std; UTF-8 conversion is lossy for output display only.

---

## 7. Extending the grader

### Add/modify a Hard problem

1. Edit/add `leetcode/src/pNNNN_*.rs` with standard self-contained code + `#[cfg(test)] mod tests`.
2. Regenerate specs:
   ```bash
   cargo run --quiet --manifest-path grader/tools/gen_rs/Cargo.toml -- .
   python3 grader/tools/build_manifest.py
   ./grader/grade selfcheck
   ```
3. Existing templates are overwritten (including header messages); adjust `time_limit_ms` in `build_manifest.py` if needed.

### Add a ladder problem

1. Add the problem row to `EASY_MEDIUM_LADDER.md` and implement + test the reference function in the appropriate `easy_medium/src/<module>.rs`.
2. Update the matching `NUMBERS` list in `grader/tools/build_manifest.py` (order must match `pub fn` order in the module).
3. Re-run `gen_rs` + `build_manifest.py`; new skeleton appears in `grader/templates/easy_medium/<module>/`.

### Customize targets/hints

- Edit `target_complexity`/`hint` extraction in `build_manifest.py` (Hard Time doc line; HINTS.md paragraphs; ladder Pattern column), or directly edit `grader/manifest.json` entries (regeneration overwrites direct edits).
- Time budgets are set per track in `build_manifest.py` (`1500`/`750` ms).

### Testing changes to the grader

- `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` inside `grader/` (7 unit tests).
- `./grader/grade selfcheck` (reference solutions must PASS).
- Failure-path smoke test:
  ```bash
  GRADER_SUBMISSIONS=/tmp/subtest ./grader/grade init --problem 1,146,42
  GRADER_SUBMISSIONS=/tmp/subtest ./grader/grade grade --problem 1,146,42
  ```
  `todo!()` skeletons should report `FAIL` with hints, not crash.

---

## 8. Example report

```text
[FAIL] easy_medium/p0001_two_sum — Two Sum
       correctness: 1/2 tests | time: 5.4 ms / 750 ms | target not met
       target complexity: Aim for the optimal pattern/complexity; hidden tests must finish within budget.
       ! Tests passed: 1/2
       ! Failed tests: arrays::tests::hash_two_pointers
       ! thread 'arrays::tests::hash_two_pointers' (20709) panicked at .../harness.rs:109:5:
       hint: Pattern: Hash map complement (see leetcode/EASY_MEDIUM_LADDER.md and docs/)
       hint: Target: Aim for the optimal pattern/complexity; hidden tests must finish within budget.
       hint: Compare with the failing test/edge case: empty/single inputs, duplicates, overflow, tie-breaking. ...

Summary:
  passed: 0/3  (correct and within budget: 0)
  failed tests/timeout: 3  compile errors: 0  missing: 0
  Focus on compile errors first, then failing edge cases, then time budgets.
```

For a correct submission within budget, the last line is `✓ correct and within time budget` and the process exits 0 when every selected submission passes.
