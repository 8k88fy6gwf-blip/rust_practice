# Timed Mock Interview Sets

Use these for timed practice. Each **coding set** = 45–60 minutes total (two problems, think-aloud, code in Rust with tests). Pair with a Rust concept question from [`../interview/QUESTIONS.md`](../interview/QUESTIONS.md) for a 60–75 minute full mock. Score with [`SCORECARDS.md`](SCORECARDS.md) and record mistakes in [`POSTMORTEM.md`](POSTMORTEM.md).

> Rule: hints in [`HINTS.md`](HINTS.md) may only be read after 15–20 minutes stuck, or during the review phase. Deep dives in [`docs/`](docs/README.md) are for after the mock.

## Coding mock sets (rotate difficulty: Medium+Hard, Hard+Hard, easy+Hard)

| Set | Problems | Focus |
|---|---|---|
| M1 | 1 Two Sum (warm-up 5 min) → 560 Subarray Sum Equals K → 42 Trapping Rain Water | Prefix hashing + two pointers |
| M2 | 239 Sliding Window Maximum → 862 Shortest Subarray with Sum at Least K | Monotonic deque |
| M3 | 84 Largest Rectangle in Histogram → 85 Maximal Rectangle | Monotonic stack + reduction |
| M4 | 200 Number of Islands (warm-up) → 127 Word Ladder → 126 Word Ladder II | BFS + path reconstruction |
| M5 | 207 Course Schedule (warm-up) → 329 Longest Increasing Path in a Matrix → 1857 Largest Color Value | Topological + DAG DP |
| M6 | 133 Clone Graph (warm-up) → 1192 Critical Connections → 803 Bricks Falling When Hit | Tarjan bridges + reverse DSU |
| M7 | 72 Edit Distance → 312 Burst Balloons → 546 Remove Boxes | Interval/sequence DP |
| M8 | 322 Coin Change (warm-up) → 691 Stickers to Spell Word → 1125 Smallest Sufficient Team | Bitmask DP/set cover |
| M9 | 79 Word Search (warm-up) → 212 Word Search II → 1044 Longest Duplicate Substring | Trie + suffix automaton |
| M10 | 146 LRU Cache → 460 LFU Cache → 295 Median from Data Stream | Design data structures |
| M11 | 20 Valid Parentheses (warm-up) → 224 Basic Calculator → 1106 Parsing Boolean Expression | Parsing/stack |
| M12 | 46 Permutations (warm-up) → 51 N-Queens → 37 Sudoku Solver | Backtracking + pruning |
| M13 | 135 Candy → 871 Refueling Stops → 2141 Maximum Running Time of N Computers | Greedy + binary search proofs |
| M14 | 149 Max Points on a Line → 218 Skyline Problem → 587 Erect the Fence | Geometry/sweep line |
| M15 | 4 Median of Two Sorted Arrays → 410 Split Array Largest Sum → 719 K-th Smallest Pair Distance | Binary search (partition + answer) |
| M16 | 239? no — 739 Daily Temperatures (warm-up) → 32 Longest Valid Parentheses → 42 Trapping Rain Water | Stack/span invariants |
| M17 | 543 Diameter (warm-up) → 124 Binary Tree Maximum Path Sum → 297 Serialize and Deserialize Binary Tree | Tree DP + ownership |
| M18 | 28? no — 14 Longest Common Prefix → 336 Palindrome Pairs → 472 Concatenated Words | Hash/trie/string |
| M19 | 1? use 202? not in workbook: 20 Valid Parentheses → 301 Remove Invalid Parentheses → 282 Expression Add Operators | Backtracking + pruning/dedupe |
| M20 | 283 Move Zeroes (warm-up) → 287? not in workbook: 384? no — 381 Insert Delete GetRandom O(1) Duplicates → 432 All O`one Data Structure | Design O(1) |

(LeetCode numbers not in `src/` are warm-ups from the ladder; solve in scratch code.)

## Full-loop mock (big company style, 75 min)

1. **5 min:** Clarify problem constraints/edge cases aloud; write down requirements.
2. **10 min:** Discuss brute force, complexity, and at least one optimization direction.
3. **35 min:** Implement in Rust with tests; talk while typing; compile/fix.
4. **10 min:** Dry-run edge cases, complexity analysis, discuss trade-offs/alternatives.
5. **15 min:** Rust language/concurrency/system questions (pick 3–5 from `interview/QUESTIONS.md`), or a project deep-dive (explain `sort-bench` architecture, atomics, SIMD, profiling).

## Full-loop mock (small company / startup style, 90 min take-home debrief)

- 20 min: walk through a project (`projects/task-cli` or `projects/tokio-service`): API design, error handling, tests, trade-offs, what you'd change at scale.
- 20 min: live extension: add a feature (e.g., TTL/expiry to KV service, persistence to CLI, cancellation to server) with tests.
- 20 min: code review of a buggy snippet: find borrow/overflow/concurrency/logic issues and fix.
- 15 min: practical Rust questions (errors, collections, async, tooling).
- 15 min: behavioral/ownership questions (what you built, debugging story, disagreement, learning).

## Mock review checklist (after every set)

- [ ] Could you restate the problem and constraints clearly before coding?
- [ ] Did you state a brute force + complexity before optimizing?
- [ ] Did you name the pattern/invariant that led to the optimized solution?
- [ ] Did you write tests/edge cases (empty, single, duplicates, overflow, unicode/bytes)?
- [ ] Did you analyze time and space accurately, including auxiliary structures?
- [ ] Did you use idiomatic Rust (`&str`, slices, `Option`, iterators, `entry`, `BTreeMap`/`BinaryHeap` correctly)?
- [ ] Did you avoid unnecessary clones/allocations and explain trade-offs?
- [ ] Did you test compile ability from memory for syntax/borrow rules?
- [ ] One concrete thing to improve next mock:
- [ ] Post-mortem row added to `POSTMORTEM.md`?
