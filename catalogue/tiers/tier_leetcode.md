# LeetCode Tier — Algorithmic & Competitive Mastery

Twenty reusable, idiomatic, zero-panic algorithmic libraries across Easy, Medium, Hard, and Near-Impossible bands—training exact data structures, complexity instincts, and borrow-checker fluency.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier lc` · `./catalogue/project_grader/pgrade init --tier lc` · `./catalogue/project_grader/pgrade grade --tier lc`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `LC-01` | [Two-Pointer & Sliding-Window Pattern Toolkit](#lc-01-two-pointer-sliding-window-pattern) *(Easy)* | Safe slice indexing,.windows(), split_at_mut, and avoiding unsigned usize underflow. | std only | [template](../templates/lc/lc_01_two_pointer_sliding_window_pattern.rs) · [tests](../tests/lc/lc_01_two_pointer_sliding_window_pattern.rs) · [solution](../solutions/lc/lc_01_two_pointer_sliding_window_pattern.rs) |
| `LC-02` | [Stack & Monotonic Queue Pattern Library](#lc-02-stack-monotonic-queue-pattern) *(Easy)* | Using Vec<T> as a stack, VecDeque<usize> for monotonic index queues, and while let Some(&top) loops. | std only | [template](../templates/lc/lc_02_stack_monotonic_queue_pattern.rs) · [tests](../tests/lc/lc_02_stack_monotonic_queue_pattern.rs) · [solution](../solutions/lc/lc_02_stack_monotonic_queue_pattern.rs) |
| `LC-03` | [Binary Tree Traversal & BST Operations Suite](#lc-03-binary-tree-traversal-bst) *(Easy)* | Option<Box<TreeNode>> ownership,.as_ref() /.as_mut(),.take(), and explicit stack frames to avoid recursion overflow. | std only | [template](../templates/lc/lc_03_binary_tree_traversal_bst.rs) · [tests](../tests/lc/lc_03_binary_tree_traversal_bst.rs) · [solution](../solutions/lc/lc_03_binary_tree_traversal_bst.rs) |
| `LC-04` | [HashMap Frequency & Prefix-Sum Query Engine](#lc-04-hashmap-frequency-prefix-sum-query) *(Easy)* | HashMap::entry().and_modify().or_insert(), HashSet lookups, and 1D/2D prefix-sum indexing. | std only | [template](../templates/lc/lc_04_hashmap_frequency_prefix_sum_query.rs) · [tests](../tests/lc/lc_04_hashmap_frequency_prefix_sum_query.rs) · [solution](../solutions/lc/lc_04_hashmap_frequency_prefix_sum_query.rs) |
| `LC-05` | [Bit Manipulation & Number Theory Primitives](#lc-05-bit-manipulation-number-theory) *(Easy)* | Built-in intrinsics (count_ones, trailing_zeros, rotate_left), checked_mul, and u128 intermediate overflow safety. | std only | [template](../templates/lc/lc_05_bit_manipulation_number_theory.rs) · [tests](../tests/lc/lc_05_bit_manipulation_number_theory.rs) · [solution](../solutions/lc/lc_05_bit_manipulation_number_theory.rs) |
| `LC-06` | [Graph Traversal, Topological Sort & Bipartite Checker](#lc-06-graph-traversal-topological-sort) *(Medium)* | Flat Vec<Vec<usize>> graph representations, 3-state color enums (Unvisited / Visiting / Visited), and VecDeque. | std only | [template](../templates/lc/lc_06_graph_traversal_topological_sort.rs) · [tests](../tests/lc/lc_06_graph_traversal_topological_sort.rs) · [solution](../solutions/lc/lc_06_graph_traversal_topological_sort.rs) |
| `LC-07` | [Dynamic Programming Pattern Solver (1D, 2D & Knapsack)](#lc-07-dynamic-programming-pattern-solver) *(Medium)* | Rolling-array mem::swap DP tables, binary search via partition_point, and reconstructing optimal solution paths. | std only | [template](../templates/lc/lc_07_dynamic_programming_pattern_solver.rs) · [tests](../tests/lc/lc_07_dynamic_programming_pattern_solver.rs) · [solution](../solutions/lc/lc_07_dynamic_programming_pattern_solver.rs) |
| `LC-08` | [Arena-Backed Trie & Prefix Autocomplete Engine](#lc-08-arena-backed-trie-prefix) *(Medium)* | Flat Vec<Node> index arenas with [usize; 26] child tables, avoiding Rc<RefCell> overhead. | std only | [template](../templates/lc/lc_08_arena_backed_trie_prefix.rs) · [tests](../tests/lc/lc_08_arena_backed_trie_prefix.rs) · [solution](../solutions/lc/lc_08_arena_backed_trie_prefix.rs) |
| `LC-09` | [Disjoint Set Union (DSU) & Minimum Spanning Tree](#lc-09-disjoint-set-union-dsu-minimum) *(Medium)* | Iterative path halving, clean index-based invariants, and sorting edge structs with sort_unstable_by_key. | std only | [template](../templates/lc/lc_09_disjoint_set_union_dsu_minimum.rs) · [tests](../tests/lc/lc_09_disjoint_set_union_dsu_minimum.rs) · [solution](../solutions/lc/lc_09_disjoint_set_union_dsu_minimum.rs) |
| `LC-10` | [Priority Queue, Sweep-Line & Interval Scheduler](#lc-10-priority-queue-sweep-line-interval) *(Medium)* | BinaryHeap<Reverse<T>> min-heaps, custom Ord / PartialOrd wrappers, and event-driven sweep-line sorting. | std only | [template](../templates/lc/lc_10_priority_queue_sweep_line_interval.rs) · [tests](../tests/lc/lc_10_priority_queue_sweep_line_interval.rs) · [solution](../solutions/lc/lc_10_priority_queue_sweep_line_interval.rs) |
| `LC-11` | [Generic Segment Tree & Fenwick (BIT) Range-Query Crate](#lc-11-generic-segment-tree-fenwick-bit) *(Hard)* | Custom Monoid traits, 1-indexed binary heap array layouts, lazy tag composition, and segment-tree binary search. | std only | [template](../templates/lc/lc_11_generic_segment_tree_fenwick_bit.rs) · [tests](../tests/lc/lc_11_generic_segment_tree_fenwick_bit.rs) · [solution](../solutions/lc/lc_11_generic_segment_tree_fenwick_bit.rs) |
| `LC-12` | [Shortest Paths & Network Flow (Dijkstra, A*, Dinic)](#lc-12-shortest-paths-network-flow) *(Hard)* | Residual graph edge-index pairing (edge_idx ^ 1), current-arc optimization pointers, and Option<u64> infinity safety. | std only | [template](../templates/lc/lc_12_shortest_paths_network_flow.rs) · [tests](../tests/lc/lc_12_shortest_paths_network_flow.rs) · [solution](../solutions/lc/lc_12_shortest_paths_network_flow.rs) |
| `LC-13` | [Advanced String Algorithms (KMP, Z, Manacher, SAM)](#lc-13-advanced-string-algorithms-kmp-z) *(Hard)* | Zero-copy &[u8] byte automata, arena-allocated suffix-link graphs, and O(n) distinct- substring counting. | std only | [template](../templates/lc/lc_13_advanced_string_algorithms_kmp_z.rs) · [tests](../tests/lc/lc_13_advanced_string_algorithms_kmp_z.rs) · [solution](../solutions/lc/lc_13_advanced_string_algorithms_kmp_z.rs) |
| `LC-14` | [Bitmask DP, Digit DP & Tree Rerooting Optimizer](#lc-14-bitmask-dp-digit-dp-tree-rerooting) *(Hard)* | Submask enumeration loops (sub = (sub - 1) & mask), two-pass rerooting DFS, and compact flat state tables. | std only | [template](../templates/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs) · [tests](../tests/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs) · [solution](../solutions/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs) |
| `LC-15` | [Dual-Heap Sliding Median & Persistent Segment Tree](#lc-15-dual-heap-sliding-median) *(Hard)* | Balanced dual-heap invariants, structural sharing via arena indices (avoiding deep clones), and versioned root handles. | std only | [template](../templates/lc/lc_15_dual_heap_sliding_median.rs) · [tests](../tests/lc/lc_15_dual_heap_sliding_median.rs) · [solution](../solutions/lc/lc_15_dual_heap_sliding_median.rs) |
| `LC-16` | [Link-Cut Trees (Dynamic Forest Connectivity & Path Queries)](#lc-16-link-cut-trees-dynamic-forest) *(Near Impossible)* | Arena-indexed Splay trees, distinguishing preferred vs. path-parent pointers, lazy reversal flags, and invariant assertions. | std only | [template](../templates/lc/lc_16_link_cut_trees_dynamic_forest.rs) · [tests](../tests/lc/lc_16_link_cut_trees_dynamic_forest.rs) · [solution](../solutions/lc/lc_16_link_cut_trees_dynamic_forest.rs) |
| `LC-17` | [Heavy-Light Decomposition (HLD) & Centroid Decomposition](#lc-17-heavy-light-decomposition-hld) *(Near Impossible)* | Iterative Euler-tour flattening, chain-head jumping loops, and O(n log n) recursive centroid partitioning. | std only | [template](../templates/lc/lc_17_heavy_light_decomposition_hld.rs) · [tests](../tests/lc/lc_17_heavy_light_decomposition_hld.rs) · [solution](../solutions/lc/lc_17_heavy_light_decomposition_hld.rs) |
| `LC-18` | [Fast Fourier Transform (FFT / NTT) & Polynomial Algebra](#lc-18-fast-fourier-transform-fft-ntt) *(Near Impossible)* | Precomputed twiddle-factor tables, modular arithmetic wrapper structs (ModInt<const P: u64>), and cache-friendly butterfly loops. | std only | [template](../templates/lc/lc_18_fast_fourier_transform_fft_ntt.rs) · [tests](../tests/lc/lc_18_fast_fourier_transform_fft_ntt.rs) · [solution](../solutions/lc/lc_18_fast_fourier_transform_fft_ntt.rs) |
| `LC-19` | [Linear-Time Suffix Tree (Ukkonen) & Palindromic Tree (Eertree)](#lc-19-linear-time-suffix-tree-ukkonen) *(Near Impossible)* | Arena-backed edge-slice intervals (start, end), careful active-length state transitions, and zero-copy substring indexing. | std only | [template](../templates/lc/lc_19_linear_time_suffix_tree_ukkonen.rs) · [tests](../tests/lc/lc_19_linear_time_suffix_tree_ukkonen.rs) · [solution](../solutions/lc/lc_19_linear_time_suffix_tree_ukkonen.rs) |
| `LC-20` | [Computational Geometry Kernel (Convex Hull, Half-Planes & Voronoi)](#lc-20-computational-geometry-kernel) *(Near Impossible)* | Exact integer orientation predicates (i128 cross products) to eliminate floating-point degeneracy bugs, and sweep-line event queues. | std only | [template](../templates/lc/lc_20_computational_geometry_kernel.rs) · [tests](../tests/lc/lc_20_computational_geometry_kernel.rs) · [solution](../solutions/lc/lc_20_computational_geometry_kernel.rs) |

<a id="lc-01-two-pointer-sliding-window-pattern"></a>

## LC-01 — Two-Pointer & Sliding-Window Pattern Toolkit

**Sub-tier:** Easy  
**ID:** `lc_01_two_pointer_sliding_window_pattern` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a tested suite of linear-time slice algorithms: sorted pair/triplet sums, longest unique substring, minimum window cover, and in-place deduplication.

- **Core Concepts:** Safe slice indexing,.windows(), split_at_mut, and avoiding unsigned usize underflow.
- **Stretch:** benchmark zero-allocation byte-slice versions against Vec<char> on UTF-8 inputs.
- **Architecture:** Four linear-time slice/string routines: converging two-pointer search on sorted slices (`two_sum_sorted`), a last-seen-index sliding window (`longest_unique_substring`), a frequency-deficit expand/shrink window operating on `char_indices()` byte boundaries (`min_window_substring`), and a read/write cursor pass (`dedup_sorted_in_place`).
- **Starter / Tests / Reference:** [`templates/lc/lc_01_two_pointer_sliding_window_pattern.rs`](../templates/lc/lc_01_two_pointer_sliding_window_pattern.rs) · [`tests/lc/lc_01_two_pointer_sliding_window_pattern.rs`](../tests/lc/lc_01_two_pointer_sliding_window_pattern.rs) · [`solutions/lc/lc_01_two_pointer_sliding_window_pattern.rs`](../solutions/lc/lc_01_two_pointer_sliding_window_pattern.rs)

### Exercises

1. Extend the toolkit with `three_sum(nums: &mut [i64], target: i64)` returning unique sorted triplets without duplicates.
2. Add a zero-allocation ASCII fast path for `min_window_substring` using `[usize; 128]` frequency tables and benchmark against the `HashMap` version.
3. Implement `trapping_rain_water(heights: &[u64]) -> u64` in O(n) time and O(1) extra space with converging pointers.
4. Write a fuzz/property test comparing `min_window_substring` against an O(n^2) brute-force window checker on random UTF-8 strings.

### Progressive Hints

<details><summary>Hint 1</summary>

For `two_sum_sorted`, widen operands to `i128` before summing and move the left pointer when the sum is too small or the right pointer when it is too large.

</details>
<details><summary>Hint 2</summary>

Track the last seen index of each `char` in `longest_unique_substring`, advancing `start` only when `prev >= start` so the window never moves backward.

</details>
<details><summary>Hint 3</summary>

In `min_window_substring`, collect `s.char_indices()` once so every slice `&s[byte_start..byte_end]` lands on valid UTF-8 boundaries; maintain `formed == required` to shrink greedily.

</details>

### References

- leetcode/docs/search_two_pointers_monotonic.md — two-pointer and sliding-window invariants
- leetcode/docs/rust_patterns.md — safe slice indexing and UTF-8 char boundary handling
- leetcode/HINTS.md — curated hints for Two Sum II, Longest Substring Without Repeating Characters, and Minimum Window Substring

**Try it:** `./catalogue/project_grader/pgrade init --project LC-01 && ./catalogue/project_grader/pgrade grade --project LC-01`

---

<a id="lc-02-stack-monotonic-queue-pattern"></a>

## LC-02 — Stack & Monotonic Queue Pattern Library

**Sub-tier:** Easy  
**ID:** `lc_02_stack_monotonic_queue_pattern` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build clean solvers for balanced parentheses, next-greater-element, largest rectangle in histogram, and O(n) sliding-window maximum.

- **Core Concepts:** Using Vec<T> as a stack, VecDeque<usize> for monotonic index queues, and while let Some(&top) loops.
- **Stretch:** implement a generic MinStack<T: Ord + Copy> with O(1) minimum queries.
- **Architecture:** Stack and deque patterns built directly on `Vec` and `VecDeque`: delimiter matching (`is_balanced_brackets`), monotonic decreasing value stack (`next_greater_elements`), monotonic increasing bar-height stack with a trailing zero sentinel (`largest_rectangle_histogram`), and monotonic decreasing index deque with front expiration (`sliding_window_max`).
- **Starter / Tests / Reference:** [`templates/lc/lc_02_stack_monotonic_queue_pattern.rs`](../templates/lc/lc_02_stack_monotonic_queue_pattern.rs) · [`tests/lc/lc_02_stack_monotonic_queue_pattern.rs`](../tests/lc/lc_02_stack_monotonic_queue_pattern.rs) · [`solutions/lc/lc_02_stack_monotonic_queue_pattern.rs`](../solutions/lc/lc_02_stack_monotonic_queue_pattern.rs)

### Exercises

1. Implement a generic `MinStack<T: Ord + Copy>` supporting O(1) `push`, `pop`, `top`, and `min`.
2. Add `daily_temperatures(temps: &[i32]) -> Vec<usize>` returning days until a warmer temperature.
3. Extend `largest_rectangle_histogram` to solve `maximal_rectangle(matrix: &[Vec<u8>]) -> u64` row by row.
4. Verify `sliding_window_max` against a naive O(n*k) scan across random arrays with duplicate values and negative numbers.

### Progressive Hints

<details><summary>Hint 1</summary>

Push indices rather than values onto monotonic stacks and deques so both distance/width calculations and window expiration are trivial.

</details>
<details><summary>Hint 2</summary>

In `largest_rectangle_histogram`, append a virtual height `0` at index `heights.len()` to flush every remaining bar from the stack in one loop.

</details>
<details><summary>Hint 3</summary>

In `sliding_window_max`, evict expired indices from the front with `front + k <= i`, pop smaller-or-equal values from the back, and emit the front once `i + 1 >= k`.

</details>

### References

- leetcode/docs/search_two_pointers_monotonic.md — monotonic stack and deque patterns
- leetcode/docs/data_structures_and_design.md — VecDeque and stack idioms in Rust
- leetcode/HINTS.md — hints for Valid Parentheses, Largest Rectangle in Histogram, and Sliding Window Maximum

**Try it:** `./catalogue/project_grader/pgrade init --project LC-02 && ./catalogue/project_grader/pgrade grade --project LC-02`

---

<a id="lc-03-binary-tree-traversal-bst"></a>

## LC-03 — Binary Tree Traversal & BST Operations Suite

**Sub-tier:** Easy  
**ID:** `lc_03_binary_tree_traversal_bst` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement recursive and iterative pre/in/post-order traversals, level-order BFS, lowest common ancestor (LCA), and BST validation/insertion.

- **Core Concepts:** Option<Box<TreeNode>> ownership,.as_ref() /.as_mut(),.take(), and explicit stack frames to avoid recursion overflow.
- **Stretch:** add Morris O(1)-space traversal and serialize/deserialize trees to compact arrays.
- **Architecture:** Owned recursive tree representation using `Option<Box<TreeNode>>`. Iterative `bst_insert` walks `&mut Option<Box<TreeNode>>` cursors without recursion; `inorder_iterative` simulates the call stack with `Vec<&TreeNode>`; `level_order` uses a `VecDeque<&TreeNode>` BFS queue; `is_valid_bst` propagates exclusive `(lo, hi)` bounds; and `lca_binary_tree` returns `(found_p, found_q, answer)` so missing targets yield `None`.
- **Starter / Tests / Reference:** [`templates/lc/lc_03_binary_tree_traversal_bst.rs`](../templates/lc/lc_03_binary_tree_traversal_bst.rs) · [`tests/lc/lc_03_binary_tree_traversal_bst.rs`](../tests/lc/lc_03_binary_tree_traversal_bst.rs) · [`solutions/lc/lc_03_binary_tree_traversal_bst.rs`](../solutions/lc/lc_03_binary_tree_traversal_bst.rs)

### Exercises

1. Add iterative preorder and postorder traversals using explicit stacks.
2. Implement `bst_delete(root: &mut Option<Box<TreeNode>>, val: i64)` handling 0, 1, and 2 children cleanly with `.take()`.
3. Add Morris O(1)-space inorder traversal and compare outputs against `inorder_iterative`.
4. Serialize and deserialize a binary tree into a compact preorder `Vec<Option<i64>>` round-trip.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `let mut cur = root;` and `cur = &mut node.left;` to insert iteratively into a BST without fighting the borrow checker or overflowing the stack.

</details>
<details><summary>Hint 2</summary>

Never validate a BST by comparing only immediate children—pass inherited `Option<i64>` lower and upper bounds down each subtree.

</details>
<details><summary>Hint 3</summary>

Track both `found_p` and `found_q` during post-order LCA traversal so querying a node that does not exist returns `None` instead of spuriously returning the other node.

</details>

### References

- leetcode/docs/data_structures_and_design.md — tree ownership patterns with Option<Box<Node>>
- leetcode/docs/rust_patterns.md — .as_deref(), .as_mut(), and cursor borrowing
- leetcode/HINTS.md — hints for Validate Binary Search Tree, Level Order Traversal, and Lowest Common Ancestor

**Try it:** `./catalogue/project_grader/pgrade init --project LC-03 && ./catalogue/project_grader/pgrade grade --project LC-03`

---

<a id="lc-04-hashmap-frequency-prefix-sum-query"></a>

## LC-04 — HashMap Frequency & Prefix-Sum Query Engine

**Sub-tier:** Easy  
**ID:** `lc_04_hashmap_frequency_prefix_sum_query` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve anagram grouping, subarray-sum-equals-K, longest consecutive sequence, and 2D immutable matrix range-sum queries in O(1) per query.

- **Core Concepts:** HashMap::entry().and_modify().or_insert(), HashSet lookups, and 1D/2D prefix-sum indexing.
- **Stretch:** implement a difference-array engine for O(1) batch range-update operations.
- **Architecture:** O(1)-amortized lookup structures built on `HashMap`, `HashSet`, and padded prefix matrices: sorted-character canonical keys (`group_anagrams`), prefix-sum frequency counting (`subarray_sum_equals_k`), sequence-start detection (`longest_consecutive_sequence`), and a `(rows + 1) x (cols + 1)` 2D inclusion-exclusion table (`NumMatrix2D`).
- **Starter / Tests / Reference:** [`templates/lc/lc_04_hashmap_frequency_prefix_sum_query.rs`](../templates/lc/lc_04_hashmap_frequency_prefix_sum_query.rs) · [`tests/lc/lc_04_hashmap_frequency_prefix_sum_query.rs`](../tests/lc/lc_04_hashmap_frequency_prefix_sum_query.rs) · [`solutions/lc/lc_04_hashmap_frequency_prefix_sum_query.rs`](../solutions/lc/lc_04_hashmap_frequency_prefix_sum_query.rs)

### Exercises

1. Replace the sorted `Vec<char>` key in `group_anagrams` with `[u32; 26]` for lowercase ASCII inputs and measure the speedup.
2. Implement a 2D difference-array engine supporting O(1) rectangular range updates followed by O(R*C) reconstruction.
3. Add `count_subarrays_divisible_by_k(nums: &[i64], k: i64) -> usize` handling negative remainders via `rem_euclid`.
4. Build `find_max_length_equal_01(bits: &[u8]) -> usize` by mapping `0 -> -1` and tracking earliest prefix-sum indices.

### Progressive Hints

<details><summary>Hint 1</summary>

In `subarray_sum_equals_k`, seed the frequency map with `(0, 1)` before scanning so subarrays starting at index `0` are counted automatically.

</details>
<details><summary>Hint 2</summary>

In `longest_consecutive_sequence`, only walk upward from values `x` where `x - 1` is absent from the `HashSet` (using `checked_sub`/`checked_add` for overflow safety) to guarantee O(n) total work.

</details>
<details><summary>Hint 3</summary>

Pad `NumMatrix2D.prefix` with an extra zero top row and left column so `sum_region` never needs boundary `if r1 == 0` branches.

</details>

### References

- leetcode/docs/data_structures_and_design.md — HashMap entry API and prefix-sum preprocessing
- leetcode/docs/rust_patterns.md — overflow-safe checked arithmetic
- leetcode/HINTS.md — hints for Group Anagrams, Subarray Sum Equals K, and Range Sum Query 2D

**Try it:** `./catalogue/project_grader/pgrade init --project LC-04 && ./catalogue/project_grader/pgrade grade --project LC-04`

---

<a id="lc-05-bit-manipulation-number-theory"></a>

## LC-05 — Bit Manipulation & Number Theory Primitives

**Sub-tier:** Easy  
**ID:** `lc_05_bit_manipulation_number_theory` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a fast math/bit-twiddling crate covering single-number XOR isolation, bitmask subset enumeration, Sieve of Eratosthenes, and fast modular exponentiation.

- **Core Concepts:** Built-in intrinsics (count_ones, trailing_zeros, rotate_left), checked_mul, and u128 intermediate overflow safety.
- **Stretch:** add Miller-Rabin deterministic primality testing for 64-bit integers.
- **Architecture:** Branch-lean bit and modular arithmetic primitives: XOR reduction (`single_number_xor`), boolean prime sieve starting each prime's sweep at `p * p` (`sieve_of_eratosthenes`), binary exponentiation widened to `u128` (`mod_pow`), iterative Euclid's algorithm (`gcd`), and linear DP popcounts via `dp[i >> 1] + (i & 1)` (`count_set_bits_range`).
- **Starter / Tests / Reference:** [`templates/lc/lc_05_bit_manipulation_number_theory.rs`](../templates/lc/lc_05_bit_manipulation_number_theory.rs) · [`tests/lc/lc_05_bit_manipulation_number_theory.rs`](../tests/lc/lc_05_bit_manipulation_number_theory.rs) · [`solutions/lc/lc_05_bit_manipulation_number_theory.rs`](../solutions/lc/lc_05_bit_manipulation_number_theory.rs)

### Exercises

1. Add `single_number_two_uniques(nums: &[i64]) -> (i64, i64)` isolating two unique elements via the lowest differing set bit.
2. Implement deterministic 64-bit Miller-Rabin primality testing reusing your `u128`-safe `mod_pow`.
3. Add `extended_gcd(a: i128, b: i128)` and `mod_inverse(a: u64, modulus: u64) -> Option<u64>`.
4. Implement a segmented sieve to enumerate primes inside `[L, R]` when `R` is up to `10^12` and `R - L <= 10^6`.

### Progressive Hints

<details><summary>Hint 1</summary>

In `mod_pow`, handle `modulus == 1` early and widen both `base` and `result` to `u128` before multiplying so `(modulus - 1)^2` never overflows.

</details>
<details><summary>Hint 2</summary>

In `sieve_of_eratosthenes`, start crossing out multiples at `p * p` because smaller composite multiples already have a prime factor less than `p`.

</details>
<details><summary>Hint 3</summary>

Every integer `i` shares all bits except its least significant bit with `i >> 1`, yielding an O(n) table for `count_set_bits_range`.

</details>

### References

- leetcode/docs/bitmask_digit_math.md — bit tricks, XOR invariants, sieves, and modular exponentiation
- leetcode/docs/rust_patterns.md — widening casts and intrinsic bit methods
- leetcode/HINTS.md — hints for Single Number, Counting Bits, and Count Primes

**Try it:** `./catalogue/project_grader/pgrade init --project LC-05 && ./catalogue/project_grader/pgrade grade --project LC-05`

---

<a id="lc-06-graph-traversal-topological-sort"></a>

## LC-06 — Graph Traversal, Topological Sort & Bipartite Checker

**Sub-tier:** Medium  
**ID:** `lc_06_graph_traversal_topological_sort` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement adjacency-list graphs supporting multi-source BFS, iterative DFS, Kahn's topological sort, cycle detection, and 2-coloring bipartiteness.

- **Core Concepts:** Flat Vec<Vec<usize>> graph representations, 3-state color enums (Unvisited / Visiting / Visited), and VecDeque.
- **Stretch:** add Tarjan's Strongly Connected Components (SCC) and bridge/articulation-point detection.
- **Architecture:** Flat `Vec<Vec<usize>>` adjacency lists supporting four core graph analyses: indegree-driven queue peel (`kahn_toposort`), iterative 3-color DFS with an explicit `(node, next_edge_idx)` stack (`has_directed_cycle`), BFS 2-coloring across disconnected components (`bipartite_coloring`), and unweighted shortest-path BFS (`bfs_shortest_distances`).
- **Starter / Tests / Reference:** [`templates/lc/lc_06_graph_traversal_topological_sort.rs`](../templates/lc/lc_06_graph_traversal_topological_sort.rs) · [`tests/lc/lc_06_graph_traversal_topological_sort.rs`](../tests/lc/lc_06_graph_traversal_topological_sort.rs) · [`solutions/lc/lc_06_graph_traversal_topological_sort.rs`](../solutions/lc/lc_06_graph_traversal_topological_sort.rs)

### Exercises

1. Modify `kahn_toposort` to use a min-heap (`BinaryHeap<Reverse<usize>>`) to return the lexicographically smallest topological order.
2. Implement iterative Tarjan's Strongly Connected Components (SCC) returning components in reverse topological order.
3. Add bridge and articulation-point detection using DFS discovery and low-link timestamps.
4. Add multi-source BFS returning shortest distances from any vertex in an initial `sources: &[usize]` slice.

### Progressive Hints

<details><summary>Hint 1</summary>

In Kahn's algorithm, a cycle exists if and only if the emitted topological ordering contains fewer than `n` vertices.

</details>
<details><summary>Hint 2</summary>

Use a 3-state enum (`Unvisited`, `Visiting`, `Visited`) for directed cycle detection; encountering a `Visiting` vertex means you found a back edge.

</details>
<details><summary>Hint 3</summary>

Loop over every starting vertex `0..n` in both cycle detection and bipartite coloring so disconnected components are never skipped.

</details>

### References

- leetcode/docs/graphs_and_search.md — BFS, DFS, Kahn's topological sort, and 2-coloring
- leetcode/docs/rust_patterns.md — flat adjacency-list graphs and iterative DFS stacks
- leetcode/HINTS.md — hints for Course Schedule, Is Graph Bipartite?, and Shortest Path

**Try it:** `./catalogue/project_grader/pgrade init --project LC-06 && ./catalogue/project_grader/pgrade grade --project LC-06`

---

<a id="lc-07-dynamic-programming-pattern-solver"></a>

## LC-07 — Dynamic Programming Pattern Solver (1D, 2D & Knapsack)

**Sub-tier:** Medium  
**ID:** `lc_07_dynamic_programming_pattern_solver` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build both top-down memoized and bottom-up space-optimized solvers for 0/1 & unbounded knapsack, edit distance, LIS (O(n log n)), and coin change.

- **Core Concepts:** Rolling-array mem::swap DP tables, binary search via partition_point, and reconstructing optimal solution paths.
- **Stretch:** verify bottom-up tables against brute-force or memoized references using proptest.
- **Architecture:** Space-optimized dynamic programming solvers: reverse-capacity 1D rolling DP (`knapsack_01`), `O(min(n, m))` double-buffered row swap (`edit_distance`), patience-sorting tails array queried with `partition_point` (`lis_length`), and forward-capacity unbounded minimum DP (`coin_change_min`).
- **Starter / Tests / Reference:** [`templates/lc/lc_07_dynamic_programming_pattern_solver.rs`](../templates/lc/lc_07_dynamic_programming_pattern_solver.rs) · [`tests/lc/lc_07_dynamic_programming_pattern_solver.rs`](../tests/lc/lc_07_dynamic_programming_pattern_solver.rs) · [`solutions/lc/lc_07_dynamic_programming_pattern_solver.rs`](../solutions/lc/lc_07_dynamic_programming_pattern_solver.rs)

### Exercises

1. Extend `lis_length` to reconstruct and return an actual longest strictly increasing subsequence using predecessor indices.
2. Add `coin_change_ways(coins: &[usize], amount: usize) -> u64` counting distinct combinations (order-independent).
3. Reconstruct the optimal edit script (Keep/Insert/Delete/Replace operations) for `edit_distance`.
4. Compare `knapsack_01` against a top-down memoized solver across 500 randomized instances.

### Progressive Hints

<details><summary>Hint 1</summary>

Iterate capacity downward (`(w..=capacity).rev()`) for 0/1 knapsack so each item is used at most once, and upward (`coin..=amount`) for unbounded coin change.

</details>
<details><summary>Hint 2</summary>

In `edit_distance`, swap the two sequences if `ys.len() > xs.len()` so auxiliary memory stays `O(min(|a|, |b|))`.

</details>
<details><summary>Hint 3</summary>

In `lis_length`, `tails.partition_point(|&t| t < x)` finds the leftmost element `>= x`, maintaining strict monotonicity without duplicates.

</details>

### References

- leetcode/docs/dynamic_programming.md — 1D/2D DP transitions, rolling arrays, and knapsack
- leetcode/docs/search_two_pointers_monotonic.md — binary search with partition_point
- leetcode/HINTS.md — hints for Coin Change, Edit Distance, and Longest Increasing Subsequence

**Try it:** `./catalogue/project_grader/pgrade init --project LC-07 && ./catalogue/project_grader/pgrade grade --project LC-07`

---

<a id="lc-08-arena-backed-trie-prefix"></a>

## LC-08 — Arena-Backed Trie & Prefix Autocomplete Engine

**Sub-tier:** Medium  
**ID:** `lc_08_arena_backed_trie_prefix` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a fast prefix tree supporting insertion, wildcard search (.), prefix counting, and word- search-II grid pruning without pointer chasing.

- **Core Concepts:** Flat Vec<Node> index arenas with [usize; 26] child tables, avoiding Rc<RefCell> overhead.
- **Stretch:** implement a compressed radix trie (Patricia tree) and measure memory savings.
- **Architecture:** Flat `Vec<TrieNode>` index arena with fixed `[usize; 26]` child tables (`usize::MAX` sentinel), storing `prefix_count` and `is_word` per node. Exact lookups, prefix queries, and recursive `.` wildcard backtracking operate on contiguous memory without `Rc<RefCell<_>>` or heap allocations per edge.
- **Starter / Tests / Reference:** [`templates/lc/lc_08_arena_backed_trie_prefix.rs`](../templates/lc/lc_08_arena_backed_trie_prefix.rs) · [`tests/lc/lc_08_arena_backed_trie_prefix.rs`](../tests/lc/lc_08_arena_backed_trie_prefix.rs) · [`solutions/lc/lc_08_arena_backed_trie_prefix.rs`](../solutions/lc/lc_08_arena_backed_trie_prefix.rs)

### Exercises

1. Add `autocomplete(&self, prefix: &str, limit: usize) -> Vec<String>` returning up to `limit` lexicographically smallest matches.
2. Implement `remove(&mut self, word: &str) -> bool` decrementing `prefix_count` and clearing unused links cleanly.
3. Use the arena Trie to prune Word Search II backtracking over a 2D character grid.
4. Refactor the trie into a compressed radix (Patricia) trie storing edge slice ranges and compare node counts.

### Progressive Hints

<details><summary>Hint 1</summary>

Check `if self.contains(word) { return; }` before incrementing `prefix_count` along the insertion path so duplicate words do not inflate prefix counts.

</details>
<details><summary>Hint 2</summary>

Factor exact string traversal into a shared `walk(&self, s: &str) -> Option<usize>` helper reused by `contains`, `starts_with`, and `count_prefix`.

</details>
<details><summary>Hint 3</summary>

In `search_wildcard`, branch across all non-`NONE` entries of `node.children` when encountering `b'.'`, and return `nodes[node_id].is_word` at the end of the pattern.

</details>

### References

- leetcode/docs/strings_tries_automata.md — arena-backed tries and wildcard matching
- leetcode/docs/rust_patterns.md — index arenas instead of Rc<RefCell<Node>>
- leetcode/HINTS.md — hints for Implement Trie, Add and Search Word, and Word Search II

**Try it:** `./catalogue/project_grader/pgrade init --project LC-08 && ./catalogue/project_grader/pgrade grade --project LC-08`

---

<a id="lc-09-disjoint-set-union-dsu-minimum"></a>

## LC-09 — Disjoint Set Union (DSU) & Minimum Spanning Tree

**Sub-tier:** Medium  
**ID:** `lc_09_disjoint_set_union_dsu_minimum` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build a generic Union-Find data structure with path compression and union-by-size, then power Kruskal's MST and dynamic component counting.

- **Core Concepts:** Iterative path halving, clean index-based invariants, and sorting edge structs with sort_unstable_by_key.
- **Stretch:** implement Rollback DSU (without path compression) for offline dynamic connectivity.
- **Architecture:** Compact `Dsu` holding parallel `parent` and `size` vectors plus a live `components` counter. `find` performs iterative path halving (`parent[x] = parent[parent[x]]`); `union` attaches the smaller tree under the larger root. `kruskal_mst` sorts a cloned edge list by weight with `sort_unstable_by_key` and stops early after selecting `n - 1` edges.
- **Starter / Tests / Reference:** [`templates/lc/lc_09_disjoint_set_union_dsu_minimum.rs`](../templates/lc/lc_09_disjoint_set_union_dsu_minimum.rs) · [`tests/lc/lc_09_disjoint_set_union_dsu_minimum.rs`](../tests/lc/lc_09_disjoint_set_union_dsu_minimum.rs) · [`solutions/lc/lc_09_disjoint_set_union_dsu_minimum.rs`](../solutions/lc/lc_09_disjoint_set_union_dsu_minimum.rs)

### Exercises

1. Implement a `RollbackDsu` (union-by-size without path compression) supporting `snapshot()` and `rollback(snap)` for offline dynamic connectivity.
2. Add a weighted/potential DSU that tracks relative differences `potential[u] - potential[v]` to solve Evaluate Division style constraints.
3. Implement Prim's MST algorithm with a binary heap and verify it agrees on total weight with `kruskal_mst`.
4. Build a minimum-cost edge-addition checker that detects redundant edges forming cycles in streaming order.

### Progressive Hints

<details><summary>Hint 1</summary>

Path halving works purely iteratively without recursion or a second compression pass, yet achieves the same amortized `O(alpha(n))` complexity.

</details>
<details><summary>Hint 2</summary>

Return `false` from `union` when both roots already match so Kruskal's loop can test `if dsu.union(e.u, e.v)` directly.

</details>
<details><summary>Hint 3</summary>

Handle `n <= 1` explicitly in `kruskal_mst` returning `Some((0, Vec::new()))` so the `chosen.len() == n - 1` check never underflows.

</details>

### References

- leetcode/docs/graphs_and_search.md — DSU invariants and Kruskal's minimum spanning tree
- leetcode/docs/data_structures_and_design.md — flat index-based data structures
- leetcode/HINTS.md — hints for Redundant Connection, Number of Provinces, and Min Cost to Connect All Points

**Try it:** `./catalogue/project_grader/pgrade init --project LC-09 && ./catalogue/project_grader/pgrade grade --project LC-09`

---

<a id="lc-10-priority-queue-sweep-line-interval"></a>

## LC-10 — Priority Queue, Sweep-Line & Interval Scheduler

**Sub-tier:** Medium  
**ID:** `lc_10_priority_queue_sweep_line_interval` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve K-way sorted list merging, meeting-room allocation, skyline silhouette generation, and task- scheduler cooldowns using binary heaps.

- **Core Concepts:** BinaryHeap<Reverse<T>> min-heaps, custom Ord / PartialOrd wrappers, and event-driven sweep-line sorting.
- **Stretch:** add an indexed priority queue supporting O(log n) arbitrary key decrease/delete.
- **Architecture:** Heap and interval-scheduling toolkit: `BinaryHeap<Reverse<(i64, usize, usize)>>` k-way merge (`merge_k_sorted`), sorted-start + end-time min-heap room allocator (`min_meeting_rooms`), sorted interval coalescence (`merge_intervals`), and O(n) idle-frame scheduling formula (`least_interval_cooldown`).
- **Starter / Tests / Reference:** [`templates/lc/lc_10_priority_queue_sweep_line_interval.rs`](../templates/lc/lc_10_priority_queue_sweep_line_interval.rs) · [`tests/lc/lc_10_priority_queue_sweep_line_interval.rs`](../tests/lc/lc_10_priority_queue_sweep_line_interval.rs) · [`solutions/lc/lc_10_priority_queue_sweep_line_interval.rs`](../solutions/lc/lc_10_priority_queue_sweep_line_interval.rs)

### Exercises

1. Add `skyline_silhouette(buildings: &[(i64, i64, i64)]) -> Vec<(i64, i64)>` using event sorting and a lazy-deletion max-heap.
2. Implement a max-heap simulation for `least_interval_cooldown` and verify it matches the O(n) closed-form result.
3. Implement `interval_intersections(a: &[(i64, i64)], b: &[(i64, i64)]) -> Vec<(i64, i64)>` in O(n + m) time.
4. Build an indexed binary heap supporting O(log n) `decrease_key` by external handle ID.

### Progressive Hints

<details><summary>Hint 1</summary>

Wrap tuples in `std::cmp::Reverse` because `std::collections::BinaryHeap` is a max-heap by default.

</details>
<details><summary>Hint 2</summary>

In `min_meeting_rooms`, pop every room whose `end <= start` before pushing the new meeting's end time; the peak heap size is the exact room count.

</details>
<details><summary>Hint 3</summary>

In `least_interval_cooldown`, compute `(max_freq - 1) * (cooldown + 1) + num_max` and take `.max(tasks.len())` to handle cases with zero idle slots.

</details>

### References

- leetcode/docs/geometry_sweep_orders.md — sweep-line events and interval scheduling
- leetcode/docs/backtracking_greedy_games.md — greedy exchange arguments for meeting rooms and cooldowns
- leetcode/HINTS.md — hints for Merge k Sorted Lists, Meeting Rooms II, and Merge Intervals

**Try it:** `./catalogue/project_grader/pgrade init --project LC-10 && ./catalogue/project_grader/pgrade grade --project LC-10`

---

<a id="lc-11-generic-segment-tree-fenwick-bit"></a>

## LC-11 — Generic Segment Tree & Fenwick (BIT) Range-Query Crate

**Sub-tier:** Hard  
**ID:** `lc_11_generic_segment_tree_fenwick_bit` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement a Fenwick tree and a lazy-propagation Segment Tree parameterized over any associative monoid for O(log n) range updates and queries. Lazy propagation defers pushing range updates down to child nodes until needed, turning O(n) range modifications into O(log n).

- **Core Concepts:** Custom Monoid traits, 1-indexed binary heap array layouts, lazy tag composition, and segment-tree binary search.
- **Stretch:** implement a 2D Fenwick tree and an iterative bottom-up segment tree.
- **Architecture:** Three complementary range-query structures: an O(n)-built 1-indexed `FenwickTree` using `i & i.wrapping_neg()`, an iterative bottom-up `SegTree<M: Monoid>` combining left and right accumulators in order (supporting non-commutative monoids), and a recursive `LazySegTree` deferring range additions in a parallel `lazy` buffer.
- **Starter / Tests / Reference:** [`templates/lc/lc_11_generic_segment_tree_fenwick_bit.rs`](../templates/lc/lc_11_generic_segment_tree_fenwick_bit.rs) · [`tests/lc/lc_11_generic_segment_tree_fenwick_bit.rs`](../tests/lc/lc_11_generic_segment_tree_fenwick_bit.rs) · [`solutions/lc/lc_11_generic_segment_tree_fenwick_bit.rs`](../solutions/lc/lc_11_generic_segment_tree_fenwick_bit.rs)

### Exercises

1. Add binary lifting `lower_bound(&self, target: i64) -> usize` on `FenwickTree` for non-negative arrays to find the first prefix >= `target` in O(log n).
2. Extend `LazySegTree` into a generic `LazyMonoidTree<M, A>` supporting both range-add and range-assign tags.
3. Implement a 2D Fenwick tree supporting point updates and sub-rectangle sums in O(log R * log C).
4. Add a `RangeMaxMonoid` and use `SegTree` to solve Range Maximum Query with dynamic point updates.

### Progressive Hints

<details><summary>Hint 1</summary>

Initialize `FenwickTree::from_slice` in O(n) by adding each node's value to its immediate parent `idx + (idx & idx.wrapping_neg())`.

</details>
<details><summary>Hint 2</summary>

In the iterative `SegTree<M>`, keep separate `acc_l` and `acc_r` accumulators so non-commutative monoids (like matrix multiplication or hash strings) fold in exact left-to-right order.

</details>
<details><summary>Hint 3</summary>

Always call `push` before recursing into children in `LazySegTree`, and recompute the parent sum immediately after returning.

</details>

### References

- leetcode/docs/data_structures_and_design.md — Fenwick trees, segment trees, and lazy propagation
- leetcode/docs/rust_patterns.md — generic trait bounds and monoid abstractions
- leetcode/HINTS.md — hints for Range Sum Query Mutable and Count of Smaller Numbers After Self

**Try it:** `./catalogue/project_grader/pgrade init --project LC-11 && ./catalogue/project_grader/pgrade grade --project LC-11`

---

<a id="lc-12-shortest-paths-network-flow"></a>

## LC-12 — Shortest Paths & Network Flow (Dijkstra, A*, Dinic)

**Sub-tier:** Hard  
**ID:** `lc_12_shortest_paths_network_flow` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Dijkstra, 0-1 BFS, Bellman-Ford/SPFA (with negative-cycle detection), Floyd-Warshall, and Dinic's maximum-flow / minimum-cut algorithm. Max-flow models resource routing, bipartite matching, and project selection by pushing augmenting flows through a residual network.

- **Core Concepts:** Residual graph edge-index pairing (edge_idx ^ 1), current-arc optimization pointers, and Option<u64> infinity safety.
- **Stretch:** add Min-Cost Max-Flow (MCMF) with Johnson potentials for assignment problems.
- **Architecture:** Non-negative weighted shortest paths via lazy-skip Dijkstra (`BinaryHeap<Reverse<(u64, usize)>>` with `Option<u64>` infinity) alongside Dinic's maximum-flow engine pairing forward and reverse residual edges via explicit `rev` indices, BFS level graphs, and per-phase `iter` current-arc pointers.
- **Starter / Tests / Reference:** [`templates/lc/lc_12_shortest_paths_network_flow.rs`](../templates/lc/lc_12_shortest_paths_network_flow.rs) · [`tests/lc/lc_12_shortest_paths_network_flow.rs`](../tests/lc/lc_12_shortest_paths_network_flow.rs) · [`solutions/lc/lc_12_shortest_paths_network_flow.rs`](../solutions/lc/lc_12_shortest_paths_network_flow.rs)

### Exercises

1. Add `min_cut_reachable(&self, s: usize) -> Vec<bool>` performing a BFS over positive residual capacity edges after `max_flow` finishes.
2. Implement 0-1 BFS with a `VecDeque` and Bellman-Ford with negative-cycle detection.
3. Add A* search accepting a heuristic closure `h: impl Fn(usize) -> u64` and verify optimality against Dijkstra.
4. Extend `Dinic` with edge costs to implement Successive Shortest Path Min-Cost Max-Flow (MCMF).

### Progressive Hints

<details><summary>Hint 1</summary>

Skip stale Dijkstra heap entries with `if dist[u] != Some(d) { continue; }` instead of implementing decrease-key.

</details>
<details><summary>Hint 2</summary>

When adding an edge in `Dinic`, record both `fwd_rev` and `bwd_rev` before pushing so the residual reverse edge stays O(1) to update.

</details>
<details><summary>Hint 3</summary>

Advance `self.iter[v] += 1` only when an edge fails to push augmenting flow; keeping `iter` across DFS calls within one BFS phase prevents re-scanning dead edges.

</details>

### References

- leetcode/docs/graphs_and_search.md — Dijkstra, residual networks, and Dinic's max-flow
- leetcode/docs/rust_patterns.md — Option<u64> infinity representation and saturating arithmetic
- leetcode/HINTS.md — hints for Network Delay Time and bipartite matching reductions

**Try it:** `./catalogue/project_grader/pgrade init --project LC-12 && ./catalogue/project_grader/pgrade grade --project LC-12`

---

<a id="lc-13-advanced-string-algorithms-kmp-z"></a>

## LC-13 — Advanced String Algorithms (KMP, Z, Manacher, SAM)

**Sub-tier:** Hard  
**ID:** `lc_13_advanced_string_algorithms_kmp_z` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Build linear-time string matchers and substring-counting engines: KMP prefix function, Z-algorithm, Manacher's longest palindrome, and Suffix Automaton. A Suffix Automaton compresses all O(n2) substrings of a text into a minimal DAG with at most 2n states.

- **Core Concepts:** Zero-copy &[u8] byte automata, arena-allocated suffix-link graphs, and O(n) distinct- substring counting.
- **Stretch:** implement Aho-Corasick multi-pattern matching with failure links.
- **Architecture:** Four zero-copy `&[u8]` linear-time string algorithms: KMP fallback table (`prefix_function`), overlapping byte-slice matcher (`kmp_search`), rightmost Z-box LCP array (`z_algorithm`), and dual odd/even radius expansion (`longest_palindrome_manacher`).
- **Starter / Tests / Reference:** [`templates/lc/lc_13_advanced_string_algorithms_kmp_z.rs`](../templates/lc/lc_13_advanced_string_algorithms_kmp_z.rs) · [`tests/lc/lc_13_advanced_string_algorithms_kmp_z.rs`](../tests/lc/lc_13_advanced_string_algorithms_kmp_z.rs) · [`solutions/lc/lc_13_advanced_string_algorithms_kmp_z.rs`](../solutions/lc/lc_13_advanced_string_algorithms_kmp_z.rs)

### Exercises

1. Use `prefix_function` to find the shortest period of a string in O(n) time.
2. Build a Suffix Automaton (SAM) on `&[u8]` to count all distinct substrings in O(n) time.
3. Implement Aho-Corasick multi-pattern matching combining an arena Trie with BFS failure links.
4. Cross-check `longest_palindrome_manacher` against `Eertree::longest_palindrome` (LC-19) on random byte slices.

### Progressive Hints

<details><summary>Hint 1</summary>

After recording a full KMP match at `j == pattern.len()`, fall back to `j = pi[j - 1]` so overlapping matches like `aba` in `ababa` are all found.

</details>
<details><summary>Hint 2</summary>

In `z_algorithm`, clamp the initial reused length to `(r - i).min(z[i - l])` whenever `i < r` to stay strictly linear.

</details>
<details><summary>Hint 3</summary>

Compute Manacher's odd (`d1`) and even (`d2`) radii separately without inserting sentinel bytes, using `isize` only for the right boundary `r = -1`.

</details>

### References

- leetcode/docs/strings_tries_automata.md — KMP prefix function, Z-algorithm, and Manacher's algorithm
- leetcode/docs/rust_patterns.md — zero-copy &[u8] slicing and index invariants
- leetcode/HINTS.md — hints for Find the Index of the First Occurrence and Longest Palindromic Substring

**Try it:** `./catalogue/project_grader/pgrade init --project LC-13 && ./catalogue/project_grader/pgrade grade --project LC-13`

---

<a id="lc-14-bitmask-dp-digit-dp-tree-rerooting"></a>

## LC-14 — Bitmask DP, Digit DP & Tree Rerooting Optimizer

**Sub-tier:** Hard  
**ID:** `lc_14_bitmask_dp_digit_dp_tree_rerooting` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Solve Traveling Salesman (TSP), Hamiltonian paths, digit-constrained counting, and all-roots tree distance sums in optimal polynomial/sub-exponential time. Bitmask DP packs visited sets into a single integer, while rerooting DP computes answers for every node as root in O(n) total time.

- **Core Concepts:** Submask enumeration loops (sub = (sub - 1) & mask), two-pass rerooting DFS, and compact flat state tables.
- **Stretch:** add Convex Hull Trick (Li Chao Tree) to optimize O(n2) DP transitions down to O(n log n).
- **Architecture:** Flat-table Held-Karp bitmask DP (`dp[mask * n + u]`) computing minimum-cost Hamiltonian cycles rooted at city `0`, paired with an iterative two-pass tree rerooting solver that gathers subtree sizes and root-0 distance sums in reverse BFS order before pushing answers downward in forward order.
- **Starter / Tests / Reference:** [`templates/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs`](../templates/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs) · [`tests/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs`](../tests/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs) · [`solutions/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs`](../solutions/lc/lc_14_bitmask_dp_digit_dp_tree_rerooting.rs)

### Exercises

1. Reconstruct the optimal TSP tour sequence by storing parent pointers or backtracking through `dp`.
2. Add a Digit DP solver counting integers in `[L, R]` with no consecutive equal digits or a target digit sum.
3. Extend `sum_of_distances_in_tree` to weighted edges `(u, v, w)`.
4. Implement a Li Chao Tree (Convex Hull Trick) to optimize linear DP transitions from O(n^2) to O(n log n).

### Progressive Hints

<details><summary>Hint 1</summary>

Flatten the TSP table into a single `Vec<u64>` of size `(1 << n) * n` for cache locality and zero nested heap allocations.

</details>
<details><summary>Hint 2</summary>

Skip masks that do not include bit `0` in TSP—fixing the starting city eliminates `n`-fold rotational symmetry.

</details>
<details><summary>Hint 3</summary>

When rerooting from parent `p` to child `u`, the `subtree[u]` nodes inside `u` get 1 closer while the remaining `n - subtree[u]` nodes get 1 farther: `ans[u] = ans[p] - subtree[u] + (n - subtree[u])`.

</details>

### References

- leetcode/docs/bitmask_digit_math.md — bitmask subset DP and digit DP templates
- leetcode/docs/dynamic_programming.md — rerooting DP on trees
- leetcode/HINTS.md — hints for Sum of Distances in Tree and Shortest Path Visiting All Nodes

**Try it:** `./catalogue/project_grader/pgrade init --project LC-14 && ./catalogue/project_grader/pgrade grade --project LC-14`

---

<a id="lc-15-dual-heap-sliding-median"></a>

## LC-15 — Dual-Heap Sliding Median & Persistent Segment Tree

**Sub-tier:** Hard  
**ID:** `lc_15_dual_heap_sliding_median` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Maintain exact running medians over sliding windows (with lazy deletion) and build a persistent segment tree answering historical K-th smallest range queries. Persistence preserves every past version of a tree in O(log n) memory per update by sharing unchanged subtrees.

- **Core Concepts:** Balanced dual-heap invariants, structural sharing via arena indices (avoiding deep clones), and versioned root handles.
- **Stretch:** implement a Treap (randomized BST) supporting O(log n) split, merge, and range reversal.
- **Architecture:** Dual-heap balancing maintaining `lower.len() == upper.len()` or `upper.len() + 1`: `RunningMedian` handles append-only streams, `sliding_window_median` adds a `delayed: HashMap<i64, usize>` tombstone table with lazy top pruning, and `PersistentArray` implements path-copying segment-tree versioning inside a single `Vec<PNode>` arena.
- **Starter / Tests / Reference:** [`templates/lc/lc_15_dual_heap_sliding_median.rs`](../templates/lc/lc_15_dual_heap_sliding_median.rs) · [`tests/lc/lc_15_dual_heap_sliding_median.rs`](../tests/lc/lc_15_dual_heap_sliding_median.rs) · [`solutions/lc/lc_15_dual_heap_sliding_median.rs`](../solutions/lc/lc_15_dual_heap_sliding_median.rs)

### Exercises

1. Upgrade `PersistentArray` into a persistent frequency segment tree answering offline/online K-th smallest queries on any subarray `a[l..=r]`.
2. Benchmark `sliding_window_median` with lazy deletion against a `BTreeMap` multiset implementation.
3. Implement a randomized Treap supporting O(log n) split, merge, and lazy range reversal.
4. Stress-test `sliding_window_median` on 10,000 random elements including heavy duplicates against sorting each window.

### Progressive Hints

<details><summary>Hint 1</summary>

Keep both heap tops unpruned as an invariant at the end of every `insert` and `erase` so `median()` is always O(1).

</details>
<details><summary>Hint 2</summary>

Track logical element counts (`lower_size`, `upper_size`) separately from raw heap lengths because delayed deletions remain buried until they reach the top.

</details>
<details><summary>Hint 3</summary>

In `PersistentArray`, allocate only `O(log n)` new nodes per `update`, copying the unchanged sibling index verbatim to share subtrees safely.

</details>

### References

- leetcode/docs/data_structures_and_design.md — dual heaps, lazy deletion, and persistent segment trees
- leetcode/docs/rust_patterns.md — arena structural sharing without Rc cloning
- leetcode/HINTS.md — hints for Find Median from Data Stream and Sliding Window Median

**Try it:** `./catalogue/project_grader/pgrade init --project LC-15 && ./catalogue/project_grader/pgrade grade --project LC-15`

---

<a id="lc-16-link-cut-trees-dynamic-forest"></a>

## LC-16 — Link-Cut Trees (Dynamic Forest Connectivity & Path Queries)

**Sub-tier:** Near Impossible  
**ID:** `lc_16_link_cut_trees_dynamic_forest` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Sleator-Tarjan Link-Cut Trees supporting O(log n) amortized link, cut, evert (reroot), and path-aggregate queries over dynamically changing forests. Link-Cut Trees partition a dynamic tree into preferred paths stored inside Splay trees, enabling fast structural edits.

- **Core Concepts:** Arena-indexed Splay trees, distinguishing preferred vs. path-parent pointers, lazy reversal flags, and invariant assertions.
- **Stretch:** stress-test 100,000 randomized link/cut/query operations against a naive O(n) oracle.
- **Architecture:** Full Sleator-Tarjan Link-Cut Tree inside a flat `Vec<LctNode>` arena. Each preferred path is stored in an auxiliary Splay tree keyed by depth; `is_root` distinguishes preferred-path children from path-parent links; `splay` pushes lazy reversal flags top-down before rotating; `access` stitches the root-to-`x` path; `make_root`, `link`, `cut`, and `path_sum` compose cleanly on top.
- **Starter / Tests / Reference:** [`templates/lc/lc_16_link_cut_trees_dynamic_forest.rs`](../templates/lc/lc_16_link_cut_trees_dynamic_forest.rs) · [`tests/lc/lc_16_link_cut_trees_dynamic_forest.rs`](../tests/lc/lc_16_link_cut_trees_dynamic_forest.rs) · [`solutions/lc/lc_16_link_cut_trees_dynamic_forest.rs`](../solutions/lc/lc_16_link_cut_trees_dynamic_forest.rs)

### Exercises

1. Augment `LctNode` to support path minimum/maximum queries alongside path sums.
2. Add lazy range addition (`add_path(u, v, delta)`) carefully maintaining subtree node counts `sz` in `pull`.
3. Solve dynamic minimum spanning forest (online edge insertion replacing the heaviest cycle edge) using LCT over edge nodes.
4. Increase the randomized oracle stress test to 100,000 operations and verify timing stays well under 1 second.

### Progressive Hints

<details><summary>Hint 1</summary>

A node `x` is the root of its auxiliary Splay tree if its parent is `NONE` or neither `parent.ch[0]` nor `parent.ch[1]` points back to `x`.

</details>
<details><summary>Hint 2</summary>

In `splay(x)`, collect ancestors up to the auxiliary root and call `push` top-down so child pointers and `rev` flags are completely fresh before performing zig-zig or zig-zag rotations.

</details>
<details><summary>Hint 3</summary>

To verify an edge exists in `cut(u, v)`, run `make_root(u)` then `find_root(v) == u`; the direct edge exists if and only if `v.parent == u && v.ch[0] == NONE`.

</details>

### References

- leetcode/docs/graphs_and_search.md — dynamic connectivity and tree decomposition concepts
- leetcode/docs/data_structures_and_design.md — arena-indexed balanced trees
- Sleator & Tarjan (1983), 'A Data Structure for Dynamic Trees', JCSS

**Try it:** `./catalogue/project_grader/pgrade init --project LC-16 && ./catalogue/project_grader/pgrade grade --project LC-16`

---

<a id="lc-17-heavy-light-decomposition-hld"></a>

## LC-17 — Heavy-Light Decomposition (HLD) & Centroid Decomposition

**Sub-tier:** Near Impossible  
**ID:** `lc_17_heavy_light_decomposition_hld` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Decompose arbitrary trees into O(log n) heavy chains for path segment-tree queries, and build a Centroid Tree for dynamic nearest-marked-node queries. Both techniques guarantee that any path between two tree nodes crosses at most O(log n) decomposed segments.

- **Core Concepts:** Iterative Euler-tour flattening, chain-head jumping loops, and O(n log n) recursive centroid partitioning.
- **Stretch:** combine HLD with lazy segment-tree range assignments and subtree updates.
- **Architecture:** Iterative Heavy-Light Decomposition avoiding recursion overflow even on deep path graphs. A BFS pass collects `parent`, `depth`, and topological `order`; a reverse pass computes subtree sizes and heavy children; an explicit stack assigns contiguous `pos` indices per chain; and an iterative segment tree answers O(log^2 n) path sums, O(log n) updates, and O(log n) LCAs.
- **Starter / Tests / Reference:** [`templates/lc/lc_17_heavy_light_decomposition_hld.rs`](../templates/lc/lc_17_heavy_light_decomposition_hld.rs) · [`tests/lc/lc_17_heavy_light_decomposition_hld.rs`](../tests/lc/lc_17_heavy_light_decomposition_hld.rs) · [`solutions/lc/lc_17_heavy_light_decomposition_hld.rs`](../solutions/lc/lc_17_heavy_light_decomposition_hld.rs)

### Exercises

1. Extend `Hld` to support edge weights by storing each edge's weight on its deeper endpoint and excluding the LCA position in the final query.
2. Combine `Hld` with `LazySegTree` (from LC-11) for range-add along arbitrary paths and whole-subtree updates (`[pos[u], pos[u] + size[u] - 1]`).
3. Implement Centroid Decomposition on the same tree representation to answer dynamic nearest-marked-node distance queries in O(log n).
4. Benchmark HLD path queries against binary-lifting LCA on a 100,000-node random tree.

### Progressive Hints

<details><summary>Hint 1</summary>

Processing nodes in reverse BFS order gives exact post-order subtree sizes without recursion.

</details>
<details><summary>Hint 2</summary>

When assigning chain positions, keep pushing light children onto a stack and follow `heavy[u]` straight down so every heavy chain occupies one contiguous interval `[pos[head], pos[u]]`.

</details>
<details><summary>Hint 3</summary>

In `path_sum` and `lca`, always climb the vertex whose chain `head` is deeper—never the vertex whose own `depth` is deeper.

</details>

### References

- leetcode/docs/graphs_and_search.md — tree traversals, LCA, and decomposition strategies
- leetcode/docs/data_structures_and_design.md — iterative segment tree layout
- cp-algorithms.com — Heavy-Light Decomposition

**Try it:** `./catalogue/project_grader/pgrade init --project LC-17 && ./catalogue/project_grader/pgrade grade --project LC-17`

---

<a id="lc-18-fast-fourier-transform-fft-ntt"></a>

## LC-18 — Fast Fourier Transform (FFT / NTT) & Polynomial Algebra

**Sub-tier:** Near Impossible  
**ID:** `lc_18_fast_fourier_transform_fft_ntt` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement iterative bit-reversal Cooley-Tukey FFT and Number Theoretic Transform (NTT) modulo 998244353 for O(n log n) polynomial multiplication, inversion, and division. NTT replaces floating- point complex roots with exact modular integers so polynomial convolutions never suffer rounding error.

- **Core Concepts:** Precomputed twiddle-factor tables, modular arithmetic wrapper structs (ModInt<const P: u64>), and cache-friendly butterfly loops.
- **Stretch:** implement polynomial exp / ln via Newton's method and solve wildcard string matching with FFT.
- **Architecture:** In-place iterative bit-reversal Cooley-Tukey Number Theoretic Transform over `F_998244353` (`119 * 2^23 + 1`, primitive root `3`). Exact modular butterflies with `u128` multiplication eliminate floating-point rounding error; `convolve_mod` pads both inputs to `(a.len() + b.len() - 1).next_power_of_two()`, multiplies pointwise, and applies the inverse transform.
- **Starter / Tests / Reference:** [`templates/lc/lc_18_fast_fourier_transform_fft_ntt.rs`](../templates/lc/lc_18_fast_fourier_transform_fft_ntt.rs) · [`tests/lc/lc_18_fast_fourier_transform_fft_ntt.rs`](../tests/lc/lc_18_fast_fourier_transform_fft_ntt.rs) · [`solutions/lc/lc_18_fast_fourier_transform_fft_ntt.rs`](../solutions/lc/lc_18_fast_fourier_transform_fft_ntt.rs)

### Exercises

1. Wrap field elements in a `ModInt<const P: u64>` struct implementing `Add`, `Sub`, `Mul`, and `Neg`.
2. Implement polynomial inversion `poly_inv(a, k)` modulo `x^k` via Newton's doubling method.
3. Add polynomial division with remainder using reversed polynomials and `poly_inv`.
4. Implement an arbitrary-modulus convolution using three NTT primes and the Chinese Remainder Theorem (CRT).

### Progressive Hints

<details><summary>Hint 1</summary>

Use `u128` for butterfly products `(v * w) % NTT_MOD`, and reduce sums/differences with a single branch rather than slow `%` division.

</details>
<details><summary>Hint 2</summary>

The inverse twiddle factor is `g^(P - 1 - (P - 1) / len) mod P`, and remember to multiply every coefficient by `n^(P - 2) mod P` after the inverse butterfly passes.

</details>
<details><summary>Hint 3</summary>

Always compute `out_len = a.len() + b.len() - 1` before rounding up to `next_power_of_two()` and truncate the final result back to `out_len`.

</details>

### References

- leetcode/docs/bitmask_digit_math.md — modular arithmetic and fast exponentiation
- cp-algorithms.com — Number Theoretic Transform (NTT) and Polynomial Algebra
- leetcode/docs/rust_patterns.md — u128 overflow-free modular multiplication

**Try it:** `./catalogue/project_grader/pgrade init --project LC-18 && ./catalogue/project_grader/pgrade grade --project LC-18`

---

<a id="lc-19-linear-time-suffix-tree-ukkonen"></a>

## LC-19 — Linear-Time Suffix Tree (Ukkonen) & Palindromic Tree (Eertree)

**Sub-tier:** Near Impossible  
**ID:** `lc_19_linear_time_suffix_tree_ukkonen` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Construct a full Suffix Tree online in O(n) using Ukkonen's algorithm (active points, suffix links, open- ended leaves) alongside an O(n) Eertree for all distinct palindromes. Both structures index every substring or palindrome in linear space by storing slice offsets instead of copied strings.

- **Core Concepts:** Arena-backed edge-slice intervals (start, end), careful active-length state transitions, and zero-copy substring indexing.
- **Stretch:** compute Longest Common Substring across K strings in linear total time.
- **Architecture:** Online O(n) Palindromic Tree (`Eertree`) supporting arbitrary `&[u8]` alphabets via `HashMap<u8, usize>` edge maps. Two sentinel roots (`len = -1` and `len = 0`) anchor odd and even palindromes; `push` follows suffix links to find the longest extendable palindrome, creates a node if absent, wires its fallback suffix link, and increments occurrence counts. `total_occurrences` propagates counts in reverse node-creation order.
- **Starter / Tests / Reference:** [`templates/lc/lc_19_linear_time_suffix_tree_ukkonen.rs`](../templates/lc/lc_19_linear_time_suffix_tree_ukkonen.rs) · [`tests/lc/lc_19_linear_time_suffix_tree_ukkonen.rs`](../tests/lc/lc_19_linear_time_suffix_tree_ukkonen.rs) · [`solutions/lc/lc_19_linear_time_suffix_tree_ukkonen.rs`](../solutions/lc/lc_19_linear_time_suffix_tree_ukkonen.rs)

### Exercises

1. Implement a `[usize; 26]` fast-path node layout for lowercase ASCII inputs and benchmark against `HashMap<u8, usize>`.
2. Add a `distinct_palindromes(&self) -> Vec<&[u8]>` method reconstructing zero-copy slices directly from `self.text`.
3. Implement Ukkonen's O(n) online Suffix Tree using arena nodes and `(start, end)` edge intervals.
4. Solve Longest Common Substring of two strings by combining your suffix structure with owner bitmasks.

### Progressive Hints

<details><summary>Hint 1</summary>

Every non-root node created during `push` has a strictly smaller node index for its `link`, so sweeping `i` from `nodes.len() - 1` down to `2` accumulates exact palindrome multiplicities in one linear pass.

</details>
<details><summary>Hint 2</summary>

Handle `new_len == 1` directly by linking single-character palindromes to the even empty root (index `1`) rather than searching from `odd_root.link`.

</details>
<details><summary>Hint 3</summary>

Store `first_end` on each node so `longest_palindrome` recovers the exact byte slice offset as `(first_end + 1 - len, len)` without copying substrings.

</details>

### References

- leetcode/docs/strings_tries_automata.md — palindromic trees (Eertree) and suffix structures
- cp-algorithms.com — Palindromic Tree / Eertree
- leetcode/HINTS.md — hints for Palindromic Substrings and Longest Palindromic Substring

**Try it:** `./catalogue/project_grader/pgrade init --project LC-19 && ./catalogue/project_grader/pgrade grade --project LC-19`

---

<a id="lc-20-computational-geometry-kernel"></a>

## LC-20 — Computational Geometry Kernel (Convex Hull, Half-Planes & Voronoi)

**Sub-tier:** Near Impossible  
**ID:** `lc_20_computational_geometry_kernel` | **Primary Stack:** `std only` | **Time Budget:** `1500 ms`

Implement Andrew's Monotone Chain convex hull, rotating calipers diameter, O(n log n) half-plane intersection, and Fortune's sweep-line Voronoi / Delaunay triangulation. Voronoi diagrams partition space into nearest-neighbor regions, powering everything from robotics pathfinding to mesh generation.

- **Core Concepts:** Exact integer orientation predicates (i128 cross products) to eliminate floating-point degeneracy bugs, and sweep-line event queues.
- **Stretch:** implement Minkowski sum of convex polygons and point-in-polygon O(log n) binary search.
- **Architecture:** Exact integer 2D computational geometry kernel built on `i128` cross products and squared distances so coordinates up to `10^12` never lose precision or overflow. `convex_hull` implements Andrew's Monotone Chain removing collinear boundary points; `diameter_squared` runs two-pointer rotating calipers around the CCW hull; and `polygon_area_twice` applies the exact shoelace determinant.
- **Starter / Tests / Reference:** [`templates/lc/lc_20_computational_geometry_kernel.rs`](../templates/lc/lc_20_computational_geometry_kernel.rs) · [`tests/lc/lc_20_computational_geometry_kernel.rs`](../tests/lc/lc_20_computational_geometry_kernel.rs) · [`solutions/lc/lc_20_computational_geometry_kernel.rs`](../solutions/lc/lc_20_computational_geometry_kernel.rs)

### Exercises

1. Implement `point_in_convex_polygon(hull: &[Point], p: Point) -> bool` in O(log n) using binary search over fan triangles.
2. Add exact segment-segment intersection using orientation predicates and collinear bounding-box checks.
3. Implement Minkowski sum of two CCW convex polygons in O(n + m) time.
4. Add half-plane intersection (Sutherland-Hodgman or sorted-angle deque) to compute the feasible region of linear inequalities.

### Progressive Hints

<details><summary>Hint 1</summary>

Always pop while `cross <= 0` (not `< 0`) in Andrew's Monotone Chain when you want strictly convex vertices without collinear interior points.

</details>
<details><summary>Hint 2</summary>

In rotating calipers, advance the antipodal pointer `j` while `|cross(h[i], h[i+1], h[j+1])| > |cross(h[i], h[i+1], h[j])|`, and update `best` against both endpoints `h[i]` and `h[i+1]`.

</details>
<details><summary>Hint 3</summary>

Handle degenerate hulls (`m <= 1` returning `0`, `m == 2` returning `dist2(h[0], h[1])`) before entering the rotating-calipers loop.

</details>

### References

- leetcode/docs/geometry_sweep_orders.md — exact predicates, convex hulls, and rotating calipers
- leetcode/docs/rust_patterns.md — exact integer math with i128
- cp-algorithms.com — Convex Hull (Andrew's monotone chain) and Rotating Calipers

**Try it:** `./catalogue/project_grader/pgrade init --project LC-20 && ./catalogue/project_grader/pgrade grade --project LC-20`

---
