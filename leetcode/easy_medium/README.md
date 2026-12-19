# leetcode_easy_medium — runnable solutions for the Easy/Medium ladder

Std-only Rust crate implementing every problem in [`../EASY_MEDIUM_LADDER.md`](../EASY_MEDIUM_LADDER.md) (192 unique problems, including the 4 Hard bonus problems in the ladder).

## Layout

| Module | Topics / sample problems |
|---|---|
| `src/arrays.rs` | arrays, hashing, two pointers, sorting, prefix sums (1, 11, 15, 56, 121, 238, 560, …) |
| `src/strings_stack.rs` | strings, stacks, sliding window, parsing (3, 20, 76, 224-style calculator 227, 394, 438, …) |
| `src/linked.rs` | linked lists + random-pointer copy, cycle helpers (2, 19, 21, 138, 141/142, 143, 148, 206, …) |
| `src/trees.rs` | traversals, BST, construct/flatten, tree DP (94, 105, 124-related, 236, 437, 543, 662, …) |
| `src/design.rs` | LRU cache, MinStack, Trie, WordDictionary, Twitter, RandomizedSet (146, 155, 208, 211, 355, 380) |
| `src/graphs.rs` | BFS/DFS, topological sort, DSU, Dijkstra, MST, grids (130, 133, 200, 207, 269, 684, 743, 1584, …) |
| `src/dp.rs` | 1D/grid/LIS/knapsack/string DP (62, 70, 139, 198, 300, 322, 416, 1143, …) |
| `src/heaps_intervals.rs` | heaps, greedy intervals, scheduling (215, 253, 347, 435, 621, 767, …) |
| `src/backtrack_bit_math.rs` | backtracking, bit tricks, math, sieve (17, 22, 39, 46, 79, 131, 204, 338, …) |

Shared `ListNode`/`TreeNode` types and helpers live in `src/lib.rs`.

## Run

```bash
cd leetcode/easy_medium
cargo test
```

Tests include LeetCode sample assertions for every implemented problem.

## How to use for practice

> **Recommended:** do not read the reference bodies first. Generate a skeleton under `submissions/` with `python3 grader/grade.py init --track easy_medium`, implement it there, and grade with `python3 grader/grade.py grade --problem <n>` — see [`../../grader/README.md`](../../grader/README.md).

1. Open the matching function in a module; read only its signature and the test, then cover the body and implement it yourself.
2. Compare your solution with the crate's after passing tests; note idiomatic differences (iterators, `partition_point`, `HashMap::entry`, `BinaryHeap<Reverse<_>>`, `split_at_mut`).
3. For deeper explanations and Rust traps, pair with [`../docs/`](../docs/README.md), [`../HINTS.md`](../HINTS.md), and [`../../interview/RUST_LANGUAGE_GUIDE.md`](../../interview/RUST_LANGUAGE_GUIDE.md).
4. Then return to the 100 Hard problems in `../../src/` and the walkthroughs in [`../walkthroughs/`](../walkthroughs/README.md).

## Notes / extensions

- Some ladder problems have multiple valid APIs; functions here use natural Rust signatures (slices/`Vec`, `Option<Box<ListNode>>`/`TreeNode`) rather than LeetCode's exact `&ListNode` signatures. The Hard crate (`../../src/`) uses LeetCode-style `Rc<RefCell<TreeNode>>` and API types.
- Hard bonus rows from the ladder: 76 (min window, Hard), 97/115 (DP, Hard), 269 (alien dictionary, Hard) are implemented here with tests too.
- Extension exercises: convert recursive tree/graph solutions to iterative; replace `Vec` conversions in linked-list helpers with pointer-level implementations; add property tests (`proptest`) comparing against `Vec::sort`.
