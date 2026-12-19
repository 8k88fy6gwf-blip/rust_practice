# Progress Tracker & Study Plan

Use this tracker alongside [`EASY_MEDIUM_LADDER.md`](EASY_MEDIUM_LADDER.md), the Hard problems in `src/`, and [`MOCK_SETS.md`](MOCK_SETS.md). Update after every session.

## Legend

- **Status:** `todo`, `attempted`, `solved-hint`, `solved-solo`, `review`
- **Confidence:** 1 (lost) → 5 (could teach it)
- Next review: spaced repetition (1 day, 3 days, 7 days, 21 days)

## 8-week study plan (adjust to your interview date)

| Week | Focus | Easy/Medium ladder goal | Hard/Deep dive | Mock |
|---|---|---|---|---|
| 1 | Arrays, hashing, two pointers, sliding window, strings | 1–2 sections, ~35 problems | Deep dives: search/monotonic | 1 timed set |
| 2 | Stacks, linked lists, binary search, intervals, heaps | Sections 2–3, 5 | Data structures deep dive | 1 set |
| 3 | Trees, BST, recursion, traversal | Section 4 | Trees + Rust patterns | 2 sets |
| 4 | Graphs: BFS/DFS, topo, Dijkstra, DSU, MST | Section 6 | Graphs deep dive | 2 sets |
| 5 | DP part 1: 1D, grid, LIS/LCS, knapsack | Section 7 | DP deep dive | 2 sets |
| 6 | DP part 2: intervals, bitmask, digit, trees | Finish 7 | Bitmask/digit + DP deep dive | 2 sets |
| 7 | Backtracking, greedy, bit manipulation, design | Section 8 | Backtracking/greedy + data structures | 2 sets |
| 8 | Full mock week + Rust language drills | Revisit weak topics | `interview/QUESTIONS.md`, `EXERCISES.md` | 4–5 sets |

## Problem log

Copy a row per problem (or maintain your own spreadsheet). Keep the log in git so you can see patterns in your mistakes.

| Date | # | Problem | Level | Status | Confidence | Time | Pattern / mistake | Next review |
|---|---:|---|---|---|---|---|---|---|
| | | | | | | | | |

## Topic confidence matrix

Rate yourself 1–5 and write the date of your last practice.

| Topic | Confidence (1–5) | Last practiced | Notes / weak subpatterns |
|---|---|---|---|
| Arrays / hashing | | | |
| Two pointers | | | |
| Sliding window | | | |
| Binary search (array / answer) | | | |
| Monotonic stack / deque | | | |
| Linked list | | | |
| Trees / BST | | | |
| Heaps / top-k | | | |
| Tries / strings | | | |
| Graphs BFS/DFS | | | |
| Topological / cycles | | | |
| Shortest paths / MST | | | |
| DSU / connectivity | | | |
| 1D / grid DP | | | |
| Interval / bitmask / digit DP | | | |
| Backtracking / pruning | | | |
| Greedy proofs | | | |
| Bit manipulation / math | | | |
| Data structure design | | | |
| Rust language fundamentals | | | |
| Rust ownership/borrowing in code | | | |
| Rust concurrency | | | |
| Rust async/Tokio | | | |
| Testing / tooling | | | |

## Spaced repetition schedule

| Repetition | When | Action |
|---|---|---|
| Learning | Day 0 | Solve (or attempt 30 min then read hints). |
| R1 | Day 1 | Re-derive the key invariant/approach from scratch on paper. |
| R2 | Day 3 | Re-implement from scratch, time-boxed; compare code. |
| R3 | Day 7 | Explain solution & complexity aloud; no notes. |
| R4 | Day 21 | Quick review: can you spot the pattern instantly? |

## Weekly review ritual

1. List all `attempted`/`solved-hint` problems; update confidence.
2. Choose the two weakest topics; re-read the matching deep dive and redo a Timed Mock set on them.
3. Extract one Rust language or codegen lesson to your notes (e.g., borrow checker pattern, iterator vs loop, integer overflow).
4. Update `SCORECARDS.md` sheet from your latest mock; target one communication and one technical improvement next week.
5. Check CI/docs (`scripts/check_docs.py`, `cargo test`) after adding any new solutions/notes.
