# Post-Mortem Log & Templates

Use after every mock or failed/assisted problem. The goal is pattern recognition and systematic error reduction, not self-criticism.

## Post-mortem template (copy per problem/mock)

```markdown
### Problem / Mock: — Date:
- **Source / Set:** (problem #, mock set M#)
- **Time used:** ___ min (first idea: ___ min, coding: ___ min, debugging: ___ min)
- **Hints used:** none / HINTS.md after ___ min / editorial
- **Outcome:** solved-solo / solved-with-hints / failed (test/compile/time)

#### What happened (facts)
- Approach attempted:
- Where I got stuck:
- Root cause:
  - [ ] Pattern not recognized (which one?):
  - [ ] Misread problem/tie-break/constraints:
  - [ ] Complexity too slow (state?):
  - [ ] Edge case (empty, duplicate, overflow, bounds, negative):
  - [ ] Rust/compile/borrow/type error:
  - [ ] Panicked / wrong answer on test:
  - [ ] Time management / planned too long:

#### Correct solution invariant (one paragraph)
- Key insight/invariant:
- Time / space:

#### Rust-specific lessons
- Collections/idioms to reuse:
- Borrow/ownership/overflow trap:

#### Retry plan
- Spaced repetition: R1 (+1d) ___ , R2 (+3d) ___ , R3 (+7d) ___ , R4 (+21d) ___
- Related problems to try next: (same pattern, ladder numbers)
- Deep dive section to re-read: `docs/____.md#...`
```

## Mistake taxonomy (use tags in the table)

| Tag | Meaning | Typical fix |
|---|---|---|
| `PATTERN` | Didn't recognize underlying pattern/structure | Review pattern index + solve 3 similar ladder problems |
| `SPEC` | Misread constraints/tie-breaking/requirements | Rephrase problem + list edge cases before coding |
| `COMPLEXITY` | Chose too-slow algorithm | Derive complexity before coding; check constraints for intended complexity (e.g., O(n log n) vs O(n²)) |
| `EDGE` | Missed empty/single/duplicate/overflow/boundary | Write edge-case checklist before submit |
| `PROOF` | Greedy/DP invariant wrong or unproven | State invariant/exchange argument; test small counterexamples |
| `RUST_SYNTAX` | Syntax/type/borrow/API misuse | Practice concept from `interview/RUST_LANGUAGE_GUIDE.md`; write small compile tests |
| `RUST_PERF` | Unnecessary clone/alloc, wrong collection, overflow | Check type/collection choice; measure; use `i64`/wrapping-safe arithmetic |
| `TIME` | Ran out of time / over-engineered | 5-min plan; implement simplest optimal first; test early |
| `COMM` | Poor explanation/clarification | Practice think-aloud in mocks; restate problem/constraints |
| `TESTING` | Didn't test/dry-run enough | Add unit tests/edge cases; dry run before saying done |

## Log

| Date | Problem / Mock | Outcome | Hints? | Tags | One-line lesson | R1 | R2 | R3 | R4 |
|---|---|---|---|---|---|---|---|---|---|
| | | | | | | | | | |

## Weekly rollup (fill at end of week)

- **Problems attempted / solved solo / with hints / failed:** ___ / ___ / ___ / ___
- **Top 3 recurring tags:** 1) ___ 2) ___ 3) ___
- **Weakest algorithm topics (from `PROGRESS_TRACKER.md`):**
- **Weakest Rust topics (from `interview/QUESTIONS.md`):**
- **Focus for next week (max 2 topics + 1 Rust concept):**
- **Mock score trend (from `SCORECARDS.md`):** Coding ___ → ___ , Rust ___ → ___ , System/Behavioral ___ → ___
- **Action items:**
  - [ ]
  - [ ]
  - [ ]
```
