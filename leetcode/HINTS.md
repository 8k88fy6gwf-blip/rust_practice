# Problem Hints, Patterns & Cross-Language Notes

A study companion to the 100 LeetCode Hard Rust solutions in `src/`. **The hints are kept separate from the source files on purpose**: try to solve each problem on your own first, using the pattern name and progressive hints, then compare with the implementation and its tests.

Each entry has:

- **Pattern** — the core algorithmic idea / data structure to reach for.
- **Hints** — progressively more specific nudges (not full solutions).
- **Reuse / where else** — other problems and real-world situations with the same shape.
- **Rust twist** — Rust-specific API, ownership, borrow-checker, or integer gotchas.
- **C / Python difference** — what changes if you write the same solution in C or Python.

The deeper theory behind the recurring patterns (DP, graphs, monotonic structures, tries, geometry, bitmasks, design, Rust idioms) is in [`docs/`](docs/README.md).

## Quick pattern index

| Pattern family | Representative problems (LeetCode numbers) | Deep dive |
|---|---|---|
| Dynamic programming (1D/2D/interval/bitmask/digit/state/path) | 72, 132, 140, 188, 312, 403, 472, 493, 546, 552, 600, 664, 689, 691, 730, 741, 818, 862, 887, 902, 943, 968, 975, 992, 1074, 1092, 1125, 1235, 1463, 1723, 1857, 2141, 2376, 2448 | [Dynamic Programming](docs/dynamic_programming.md) |
| Graphs, grids, DSU, shortest paths, games | 126, 127, 212, 329, 332, 407, 685, 765, 778, 803, 815, 827, 864, 913, 1192, 1368, 1857, 2493 | [Graphs & Search](docs/graphs_and_search.md) |
| Monotonic stacks/queues, sliding window, two pointers, binary search, prefix counting | 4, 10, 11, 19, 26, 32, 42, 84, 85, 154, 164, 239, 315, 321, 327, 354, 410, 440, 493, 632, 719, 862, 992, 1074, 1235, 2141, 2448 | [Search, Two Pointers & Monotonic Structures](docs/search_two_pointers_monotonic.md) |
| Heaps, ordered maps, caches & data-structure design | 23, 28, 38, 44, 46, 48, 61, 65, 149, 218, 239, 295, 352, 381, 407, 432, 460, 480, 715, 732, 895, 975, 1235 | [Data Structures & Design](docs/data_structures_and_design.md) |
| Strings, tries, automata, parsing | 32, 72, 126, 127, 132, 140, 212, 224, 282, 297, 301, 332, 336, 472, 564, 600, 691, 726, 730, 828, 854, 902, 943, 1044, 1092, 1106, 2376 | [Strings, Tries & Automata](docs/strings_tries_automata.md) |
| Bitmask, digit DP, bit manipulation, number theory | 6, 37, 51, 233, 552, 564, 600, 691, 902, 943, 1125, 164, 149, 1723, 2376 | [Bitmask, Digit DP & Number Theory](docs/bitmask_digit_math.md) |
| Geometry, sweep line, order statistics/weighted median | 149, 164, 218, 480, 715, 732, 2448 | [Geometry, Sweep Line & Order Statistics](docs/geometry_sweep_orders.md) |
| Backtracking, greedy & game search | 37, 51, 135, 140, 212, 282, 301, 679, 818, 854, 871, 913, 943, 1723 | [Backtracking, Greedy & Games](docs/backtracking_greedy_games.md) |

---

## Problem-by-problem guide

### 1. 4. Median of Two Sorted Arrays (`p0004_median_of_two_sorted_arrays`)
- **Pattern:** Binary search on a partition of the shorter array.
- **Hints:** Binary search the number of elements taken from the shorter array; the rest come from the other. A valid partition satisfies `leftA <= rightB` and `leftB <= rightA`; handle empty sides with `-inf/+inf` sentinels. For even length average the two middle values.
- **Reuse / where else:** k-th smallest in two sorted streams; rank/order-statistic queries combining sorted sources (log merge, external sort).
- **Rust twist:** `usize` subtraction underflows when `i == 0`; use `if i == 0 { i32::MIN } else { a[i-1] }` rather than arithmetic. `f64` only at the final median.
- **C / Python difference:** C needs careful `(lo+hi)/2` overflow avoidance and pointer bounds; Python indexing is easy but needs care not to allocate merged arrays; both share the O(log min(m,n)) partition logic.

### 2. 23. Merge k Sorted Lists (`p0023_merge_k_sorted_lists`)
- **Pattern:** K-way merge with a min-heap.
- **Hints:** Put the current head of every non-empty list into a heap keyed by value. Pop the smallest, append it to the output, and push its successor. A dummy head simplifies linking.
- **Reuse / where else:** merging sorted log files/runs, external merge sort, top-k across sorted streams, multiway interval merging.
- **Rust twist:** `BinaryHeap` is a max-heap — use `Reverse` or a custom `Ord`; owning nodes via `Option<Box<ListNode>>` requires moving `next` out with `take()` rather than aliasing pointers.
- **C / Python difference:** C implements heap operations manually and manages list pointers; Python's `heapq` is min-heap and list nodes are GC objects, but you still need tie-breaker tuples to avoid comparing nodes.

### 3. 25. Reverse Nodes in k-Group (`p0025_reverse_nodes_in_k_group`)
- **Pattern:** Linked-list block reversal with a dummy head.
- **Hints:** For each block, first verify k nodes remain. Detach the block, reverse its pointers, then stitch the new tail/head to the previous group and the next block.
- **Reuse / where else:** in-place linked-list chunk operations, buffer/stream framing, batch reversal in paging/cache lists.
- **Rust twist:** `Option<Box<ListNode>>` makes pointer rewiring ownership-driven; repeatedly `take()` the `next` field, and use a helper returning the new head. `unsafe` is avoidable but `&mut` aliasing must be respected.
- **C / Python difference:** C can freely juggle raw `Node*` pointers; Python objects need explicit `next` reassignment and loops are slower but simpler to write.

### 4. 32. Longest Valid Parentheses (`p0032_longest_valid_parentheses`)
- **Pattern:** Stack of indices (or DP).
- **Hints:** Push indices of `(`; on `)`, if the stack is non-empty pop one and update `max(i - stack.top())`, otherwise push `i` as the new base. Seeding the stack with `-1` handles prefixes starting at index 0.
- **Reuse / where else:** balanced-delimiter parsing/validation, computing maximal well-formed substrings, matching brackets in editors/compilers.
- **Rust twist:** `Vec<i32>` or `Vec<isize>` for sentinel `-1`; iterate `.bytes()`/`.chars()`; avoid mixing `i32` and `usize` by checking the stack sentinel explicitly.
- **C / Python difference:** C needs a dynamically sized/presized stack array; Python's list stack is concise and safe; both use the same index logic.

### 5. 37. Sudoku Solver (`p0037_sudoku_solver`)
- **Pattern:** Backtracking with row/column/box bitmasks.
- **Hints:** Precompute 9-bit masks for digits already present in each row, column and 3×3 box. Find an empty cell, try digits not in the union of masks, recurse, and restore masks on failure.
- **Reuse / where else:** exact-cover style constraint satisfaction, scheduling/timetabling, Latin squares, puzzle solvers.
- **Rust twist:** `u16` bitmasks and `mask & (1 << d)` checks avoid bounds-heavy sets; mutating a `&mut [[u8;9];9]` recursively is fine as long as loops copy indices/values before recursion to satisfy the borrow checker.
- **C / Python difference:** C uses raw arrays and manual recursion; Python can use `set`s but bitsets are still faster; Python's recursion limit matters for deep searches.

### 6. 41. First Missing Positive (`p0041_first_missing_positive`)
- **Pattern:** In-place cyclic placement / index-as-value hashing.
- **Hints:** Only values in `1..=n` matter. Repeatedly swap `nums[i]` into position `nums[i]-1` when the destination holds a different valid value. Then the first index `i` with `nums[i] != i+1` gives the answer `i+1`; else `n+1`.
- **Reuse / where else:** memory-bounded presence sets, object-id compaction, finding duplicate/missing IDs in dense integer domains.
- **Rust twist:** Use `while` to continue swapping the new value; convert to `usize` only after range check; `slice::swap` is safe, catch infinite loops when `nums[i] == nums[dest]`.
- **C / Python difference:** C requires manual bounds checks and `int` swapping; Python can allocate a `set`/boolean array more easily but violates the O(1)-extra-space spirit.

### 7. 42. Trapping Rain Water (`p0042_trapping_rain_water`)
- **Pattern:** Two pointers with prefix/suffix maxima (or monotonic stack).
- **Hints:** Move the pointer on the lower side; the water at that column is determined by the maximum height seen on that side and its own height. Process inward until pointers cross.
- **Reuse / where else:** terrain/volume profiles, histogram enclosure queries, stock span/next-greater style scans.
- **Rust twist:** Use index variables and `nums[l].max(...)`; `usize` decrements need guards (`while l < r`). Alternative DP arrays use extra memory; two pointers O(1) space.
- **C / Python difference:** C is pointer arithmetic similar to Rust; Python loops are concise but slow on large inputs; both O(n).

### 8. 51. N-Queens (`p0051_n_queens`)
- **Pattern:** Backtracking row-by-row with column/diagonal bitmasks.
- **Hints:** Place one queen per row; track occupied columns and both diagonals as bitmasks (or sets). At the last row, convert the placement into the required `Vec<String>` board.
- **Reuse / where else:** permutation search with constraints, exact cover, placement/scheduling with conflicts, chess puzzles.
- **Rust twist:** Bitmask shifts by row/column; recursion with `&mut Vec<usize>` and restoring push/pop; build strings with `String::from_utf8`/`String` concatenation.
- **C / Python difference:** C uses boolean arrays and fixed buffers; Python uses sets and list-of-strings; both are exponential, pruning is what matters.

### 9. 72. Edit Distance (`p0072_edit_distance`)
- **Pattern:** String DP with rolling 1D array.
- **Hints:** `dp[j]` = edit distance between a prefix of `word1` and first `j` chars of `word2`. Update in-place with a `prev` (diagonal) temporary: replace cost is diagonal, insert/delete costs are left/up neighbors. First row is `0..=n`.
- **Reuse / where else:** diff tools, spell correction, sequence alignment (DNA), fuzzy matching, weighted edit distance variants.
- **Rust twist:** Iterate bytes (`as_bytes`) for ASCII LeetCode inputs; keep `prev_diag` before overwriting; no borrow issues with rolling arrays.
- **C / Python difference:** C 2D arrays can blow stack for large strings (heap-allocate); Python's arbitrary strings make indexing easy but a naive 2D list is memory-heavy; rolling rows are universal.

### 10. 84. Largest Rectangle in Histogram (`p0084_largest_rectangle_in_histogram`)
- **Pattern:** Monotonic increasing stack of indices.
- **Hints:** Push indices with non-decreasing heights; when a shorter bar appears, pop taller bars and compute `height * (current_index - new_top - 1)`. Append a sentinel zero height at the end to flush the stack.
- **Reuse / where else:** largest submatrix/histogram areas, stock span, next smaller/greater element, skyline/volume problems.
- **Rust twist:** Store `usize` indices, use `heights.len()` sentinel index; avoid empty-stack underflow via width calculation with `wrapping`/checked `unwrap_or(0)` style.
- **C / Python difference:** C fixed stack array + manual top; Python list with append/pop; monotonic stack invariant identical.

### 11. 0085. Maximal Rectangle (`p0085_maximal_rectangle`)
- **Pattern:** Row-by-row histogram + largest rectangle stack.
- **Hints:** Maintain `heights[col]` of consecutive 1s ending at the current row; for each row run the monotonic-stack largest-rectangle algorithm over `heights`. Max area over all rows.
- **Reuse / where else:** binary matrix pattern detection, image region analysis, maximal all-ones submatrix.
- **Rust twist:** `Vec<usize>` heights; borrow row chars/bytes without allocations; reset height to 0 on `'0'`.
- **C / Python difference:** C 2D grids are contiguous arrays; Python lists of strings; same algorithm, Python overhead in nested loops.

### 12. 0124. Binary Tree Maximum Path Sum (`p0124_binary_tree_maximum_path_sum`)
- **Pattern:** Post-order DFS returning best downward gain and tracking global max.
- **Hints:** For each node, recursively get best gains from left/right, clamp them to `>= 0`; update the global answer with `node + left_gain + right_gain`; return `node + max(left_gain, right_gain)` upward.
- **Reuse / where else:** tree diameter/path sums, DP on trees, max subarray generalization on hierarchical data.
- **Rust twist:** LeetCode tree nodes use `Rc<RefCell<TreeNode>>`; clone child handles or borrow briefly to avoid holding `RefCell` borrows across recursion. Define an explicit `Option<TreeNode>` representation if working locally.
- **C / Python difference:** C raw pointers and recursive helper with `int*` global; Python object references and `nonlocal`/list accumulator; Rust ownership makes tree navigation the main syntax hurdle.

### 13. 0126. Word Ladder II (`p0126_word_ladder_ii`)
- **Pattern:** BFS distances + DFS reconstruction of all shortest paths.
- **Hints:** BFS from `begin_word` to compute shortest distance to each reachable word (wildcard pattern buckets or 26-letter mutations speed adjacency lookup). Then DFS from `begin` following edges whose distance is exactly `dist+1`, collecting paths when `end` is reached.
- **Reuse / where else:** shortest path DAG enumeration, state-space planning, dependency upgrade chains, puzzle solvers.
- **Rust twist:** `HashMap<String, usize>` distances, `VecDeque`; building neighbor lists without borrowing the map mutably while iterating; avoid cloning all strings by using Rc/indices if needed.
- **C / Python difference:** C needs custom string hashing/sets and manual allocations; Python's `set`/`deque` make it concise but generating mutations still dominates.

### 14. 0127. Word Ladder (`p0127_word_ladder`)
- **Pattern:** Unweighted shortest path BFS.
- **Hints:** Treat words differing by one character as edges. Either pre-group words by wildcard patterns (`h*t`) or mutate each position over `a..z`. Track visited distances and return level when `end_word` is found.
- **Reuse / where else:** shortest transformation sequences, graph connectivity via one-step changes, BFS on implicit graphs.
- **Rust twist:** `HashSet<String>` visited, `VecDeque<String>`; for mutations convert to byte vector (ASCII), restore the original char after trying each letter; wildcard grouping uses `HashMap<String, Vec<String>>`.
- **C / Python difference:** C string mutation/duplication is error-prone; Python's strings are immutable and copying is easy, but wildcard map keys are similarly effective.

### 15. 0132. Palindrome Partitioning II (`p0132_palindrome_partitioning_ii`)
- **Pattern:** Precompute palindrome table + prefix DP.
- **Hints:** `is_pal[i][j] = s[i] == s[j] && (j-i<2 || is_pal[i+1][j-1])`. Then `dp[i]` = min cuts for `s[..i]`: for each `j < i` with palindrome `s[j..i]`, `dp[i] = min(dp[i], dp[j]+1)`. Answer `dp[n]-1` if dp counts partitions.
- **Reuse / where else:** palindrome segmentation, palindromic substrings (5), min palindromic partition (131), string compression decision problems.
- **Rust twist:** `Vec<Vec<bool>>` fine for n≤2000; note `dp[0]=0` and loop order; compare bytes for speed.
- **C / Python difference:** C 2D `bool` allocation needs care; Python 2D lists straightforward but memory-heavy; center-expansion palindrome detection can avoid the table.

### 16. 0135. Candy (`p0135_candy`)
- **Pattern:** Two greedy sweeps.
- **Hints:** Initialize all candies to 1. Left-to-right: if rating rises, give `left[i-1]+1`. Right-to-left: if rating falls relative to next, ensure `right[i] >= right[i+1]+1` and take max with existing. Sum.
- **Reuse / where else:** fairness/constraint propagation on arrays, hill-climbing local constraints, minimum resource assignment.
- **Rust twist:** `Vec<i32>` or `Vec<usize>`; avoid signed/unsigned mixing; `iter().sum()` cleanly folds.
- **C / Python difference:** Same arrays; Python list comprehension/two-pass concise; runtime O(n).

### 17. 0140. Word Break II (`p0140_word_break_ii`)
- **Pattern:** Memoized DFS over string indices.
- **Hints:** For each start index, try every dictionary word matching a prefix; recursively get sentences for the remainder; prepend the word. Memoize unsplittable indices to prune exponential repeats.
- **Reuse / where else:** segmentation with output enumeration, parsing natural language, tokenization, regex/parser alternatives.
- **Rust twist:** Recursion returning `Vec<String>`; memo `HashMap<usize, Vec<String>>`; avoid holding mutable borrow of memo while recursing (compute then insert); cloning strings is expected for the result.
- **C / Python difference:** C needs manual dynamic arrays/string joins; Python `@lru_cache` on index is very concise; both output-sensitive.

### 18. 0149. Max Points on a Line (`p0149_max_points_on_a_line`)
- **Pattern:** For each anchor, hash normalized slopes.
- **Hints:** Compute `(dy, dx)` relative to anchor; reduce by gcd; normalize sign so slope direction is canonical (e.g., `dx > 0` or `dx == 0 && dy > 0`). Count duplicates separately. Max `count[slope] + duplicates` over anchors.
- **Reuse / where else:** collinearity/geometry grouping, angle normalization, direction-keyed aggregations.
- **Rust twist:** `HashMap<(i32,i32), i32>`, handle `dx==0` vertical; implement gcd or use `num`-free helper; avoid division by zero.
- **C / Python difference:** C pair key hashing requires custom struct/hash; Python uses tuple keys and `math.gcd` directly.

### 19. 0154. Find Minimum in Rotated Sorted Array II (`p0154_find_minimum_in_rotated_sorted_array_ii`)
- **Pattern:** Binary search with duplicate handling.
- **Hints:** Compare `nums[mid]` with `nums[hi]`: if greater, minimum is right (`lo=mid+1`); if less, minimum is left (`hi=mid`); if equal, duplicates make the side ambiguous, so safely shrink `hi-=1`.
- **Reuse / where else:** rotated array search (33/81), duplicate-tolerant binary search, peak finding with noise.
- **Rust twist:** `usize` midpoint `lo + (hi-lo)/2`; `hi-=1` only when `lo<hi`; careful with empty arrays (not in constraints).
- **C / Python difference:** Same comparisons; C pointer arithmetic may be used; Python ints fine.

### 20. 0164. Maximum Gap (`p0164_maximum_gap`)
- **Pattern:** Pigeonhole bucket sort.
- **Hints:** If n<2 return 0. Find min/max; ideally adjacent gap ≥ `ceil((max-min)/(n-1))`. Create buckets of that width, tracking each non-empty bucket's min and max; maximum gap is between `bucket[i].max` and `next_nonempty.min`.
- **Reuse / where else:** streaming quantiles/spacing analysis, approximate sorting, histogram bucketing.
- **Rust twist:** Convert to `i64` for `max-min` difference and bucket index to avoid overflow; `usize` arithmetic on bucket index after casting.
- **C / Python difference:** C 32-bit subtraction can overflow; Python big integers remove overflow but float ceil must be computed exactly `(diff + n - 2)/(n-1)`.

### 21. 0188. Best Time to Buy and Sell Stock IV (`p0188_best_time_to_buy_and_sell_stock_iv`)
- **Pattern:** DP over transactions with hold/cash arrays.
- **Hints:** For up to `k` transactions, maintain `hold[j]` (best balance holding stock after ≤j transactions) and `cash[j]` (best balance without stock). For each price update in the right order (j descending or using previous arrays) to avoid using the same day twice.
- **Reuse / where else:** state-machine DP on sequences, at-most-k operations with transitions, stock trading variants.
- **Rust twist:** Use `i64` for balances and `i64::MIN/4` sentinel to avoid underflow; clone arrays per day is safe but rolling updates are faster.
- **C / Python difference:** C arrays and overflow risk; Python ints unbounded; if k≥n/2 the greedy unlimited-transaction variant is a useful optimization.

### 22. 0212. Word Search II (`p0212_word_search_ii`)
- **Pattern:** Trie of dictionary words + DFS backtracking on grid.
- **Hints:** Insert all words into a trie. DFS from each cell along trie edges matching the board; mark visited in place (temporarily flip char), collect words at terminal nodes, prune trie leaves when words are found.
- **Reuse / where else:** dictionary matching in grids/text, autocomplete with spatial constraints, Boggle, board games.
- **Rust twist:** Trie nodes can store `HashMap<u8, usize>` or array `[i32;26]`; mutable trie borrowing during DFS needs index-based children (`usize`) rather than recursive `&mut` refs; use `Vec<Vec<u8>>` board.
- **C / Python difference:** C trie pointer structures + manual freeing; Python dict-of-dicts trie is easy but slower; Rust 26-bit/array nodes are fast.

### 23. 0218. The Skyline Problem (`p0218_the_skyline_problem`)
- **Pattern:** Sweep line with events + max-height multiset/heap.
- **Hints:** Create events at building start/end; sort by x with starts processed before ends at equal x. Maintain active heights in a multiset (or lazy-deletion max-heap); whenever the current max height changes, emit a skyline point.
- **Reuse / where else:** interval coverage/depth over time, rectangle union area, resource usage overlays, computational geometry sweeps.
- **Rust twist:** Event sorting with custom tuple keys; multiset via `BTreeMap<i32,usize>` (remove when count hits 0) or `BinaryHeap` with lazy deletion and a `HashMap` of active counts; skip duplicate skyline heights.
- **C / Python difference:** C lacks built-in ordered maps — implement heap with lazy deletion; Python can use heapq (max via negation) with lazy counters; BTreeMap in Rust is straightforward.

### 24. 0224. Basic Calculator (`p0224_basic_calculator`)
- **Pattern:** Stack-based expression evaluation, single pass.
- **Hints:** Maintain `result`, `sign`, `number`; when seeing a digit accumulate; on `+/-` fold the pending term into `result` and set sign; on `(` push `(result, sign)` and reset; on `)` finish current subexpression, pop context and multiply by sign.
- **Reuse / where else:** expression parsers, tokenizers, calculator/configuration DSLs, arithmetic evaluators.
- **Rust twist:** Iterate bytes of ASCII input; `Vec<(i64,i64)>` stack; handle end-of-string by folding final term; no recursion needed.
- **C / Python difference:** C manual stack arrays/pointer scans; Python can use indexes/chars; both O(n).

### 25. 0233. Number of Digit One (`p0233_number_of_digit_one`)
- **Pattern:** Digit-position combinatorics.
- **Hints:** For each decimal place `factor` (`1,10,100,...`), decompose n into `high`, `cur`, `low`. Count occurrences of 1 at that place: `high * factor`, plus `low + 1` if `cur > 1`, plus `factor` if `cur == 1` (with `high=0` guard). Sum.
- **Reuse / where else:** digit-frequency counting, combinatorics of decimal representations, similar formulas for digit d.
- **Rust twist:** Use `i64` for `factor` and `high * factor` to avoid overflow; loop while factor <= n; careful when n=0.
- **C / Python difference:** C `int` overflow for large n requires 64-bit types; Python unbounded but same loop; formula identical.

### 26. 0239. Sliding Window Maximum (`p0239_sliding_window_maximum`)
- **Pattern:** Monotonic decreasing deque of indices.
- **Hints:** Remove from back while outgoing new value is ≥ back value; push index; remove front index when it leaves the window; front is the max for each completed window.
- **Reuse / where else:** streaming max/min over fixed windows, stock spans, rate limiting, monotonic queue optimization in DP.
- **Rust twist:** `VecDeque<usize>`; compare by indexing `nums[*deque.back().unwrap()]`; push result `nums[front]`.
- **C / Python difference:** C ring buffer or array indices; Python `collections.deque`; same monotonic invariant.

### 27. 0282. Expression Add Operators (`p0282_expression_add_operators`)
- **Pattern:** Backtracking over operand splits with precedence tracking.
- **Hints:** At each index, try all substrings without leading zeros as next operand. Track `eval` and `prev` (last term): `+` adds, `-` subtracts, `*` changes the contribution via `prev` to respect precedence. When index reaches end and eval equals target, emit expression.
- **Reuse / where else:** expression generation, equation puzzles, operator-precedence search, game tree enumeration.
- **Rust twist:** Parse substring incrementally to avoid repeated `parse()`; use `i64` for values; build expression string incrementally (`format!`/push_str). Backtracking indices avoid borrow issues.
- **C / Python difference:** C string formatting/dynamic arrays; Python recursion with string concatenation easy; overflow concerns in C/Rust require 64-bit.

### 28. 0295. Find Median from Data Stream (`p0295_find_median_from_data_stream`)
- **Pattern:** Two heaps (lower max-heap + upper min-heap).
- **Hints:** Keep all lower-half elements in a max-heap and upper-half in a min-heap with size balance (`lo.len() == hi.len()` or `lo.len() == hi.len()+1`). Insert into correct side, rebalance; median is top of lo or average of tops when equal sizes.
- **Reuse / where else:** streaming quantiles, real-time analytics, running median filters, weighted median variants.
- **Rust twist:** `BinaryHeap<i32>` for max-heap, `BinaryHeap<Reverse<i32>>` for min-heap; handle negative/duplicate values; f64 median conversion.
- **C / Python difference:** C needs own heap implementation; Python `heapq` has min-heap so lower half stores negated values.

### 29. 0297. Serialize and Deserialize Binary Tree (`p0297_serialize_and_deserialize_binary_tree`)
- **Pattern:** Preorder traversal with null markers.
- **Hints:** Serialize: preorder nodes separated by commas, `#` for null. Deserialize: split tokens, recursively consume values; each `#` returns `None`, otherwise build node and recurse left/right.
- **Reuse / where else:** tree persistence/protocol encoding, AST serialization, disk/session state, network messages.
- **Rust twist:** LeetCode's tree type may be `Option<Rc<RefCell<TreeNode>>>`; design serializer using `Ref`/clone or define own `Option<Box<Node>>`; deserializer returns owned `Option<Box<Node>>` (conversion complexities are a classic LeetCode Rust wall).
- **C / Python difference:** C manual `malloc`/`free` tree nodes and char buffers; Python objects + `split`; Rust ownership types make structure encoding/decoding a lesson in `Box` vs `Rc<RefCell>`.

### 30. 0301. Remove Invalid Parentheses (`p0301_remove_invalid_parentheses`)
- **Pattern:** BFS/DFS with minimal removals + deduplication.
- **Hints:** Count unmatched `)`/`(` to know minimum removals. DFS left-to-right with `open` balance and remaining removals: remove a `)` only when valid, skip duplicate removals at same depth; remove redundant `(` symmetrically. Collect results at end when removals are 0.
- **Reuse / where else:** fuzzy delimiter repair, configuration syntax correction, constrained string editing.
- **Rust twist:** Work with `Vec<u8>`/`Vec<char>`, build strings; `HashSet<String>` for dedupe; recursion with small `Vec<char>` and restore operations; watch index math when skipping adjacent duplicates.
- **C / Python difference:** C needs manual hash set or sorting to dedupe; Python set + memo easy; BFS level approach works everywhere.

### 31. 0312. Burst Balloons (`p0312_burst_balloons`)
- **Pattern:** Interval DP choosing the last burst.
- **Hints:** Pad array with 1s at both ends. Let `dp[l][r]` = max coins from bursting `nums[l..=r]`; try each `i` with `dp[l][i-1] + dp[i+1][r] + nums[l-1]*nums[i]*nums[r+1]` (i burst last, neighbors are boundaries). Compute by increasing length.
- **Reuse / where else:** matrix-chain multiplication, optimal BST, interval elimination games, polygon triangulation.
- **Rust twist:** `Vec<Vec<i64>>` or `i32` (values fit but intermediate products could be large; i64 safer); careful boundaries with padded vector.
- **C / Python difference:** C 2D heap allocation or fixed max-size array; Python nested lists; same O(n³), n≤300 okay.

### 32. 0315. Count of Smaller Numbers After Self (`p0315_count_of_smaller_numbers_after_self`)
- **Pattern:** Fenwick tree (BIT) + coordinate compression.
- **Hints:** Compress sorted unique values to ranks. Sweep from right to left: query BIT prefix count of ranks smaller than current, then add current rank. Fenwick O(log n) per element.
- **Reuse / where else:** range frequency queries, order statistics, inversion counting, sweep-line counting.
- **Rust twist:** 1-indexed BIT `Vec<usize>`; `binary_search` for ranks; `i64` output if counts; `usize` index conversion.
- **C / Python difference:** C manual arrays; Python `bisect` + BIT or sorted list O(n²) trap; Fenwick is fast in all three.

### 33. 0321. Create Maximum Number (`p0321_create_maximum_number`)
- **Pattern:** Monotonic stack for max subsequence of length k + lexicographic merge.
- **Hints:** For each split `k1+k2=k` within lengths, extract lexicographically maximum subsequence of length k1 from A (stack pop smaller while enough remaining) and k2 from B; merge the two monotonically to maximize lexicographic order. Take max over splits.
- **Reuse / where else:** lexicographically largest subsequence, greedy sequence construction, merging sorted/ordered digit streams, drop-digits variants.
- **Rust twist:** Slices `&[i32]`; stack vectors; merge helper compares remaining slices lexicographically (don't use naive pointer/value only); avoid allocation by loops.
- **C / Python difference:** C pointers and manual array allocation; Python slice comparisons can simplify lexicographic comparison; logic same.

### 34. 0327. Count of Range Sum (`p0327_count_of_range_sum`)
- **Pattern:** Prefix sums + merge-sort counting (or BIT).
- **Hints:** Compute prefix sums `P[0..=n]` as `i64`. Count pairs `i<j` with `lower <= P[j]-P[i] <= upper` using modified merge sort: during merge, for each right-half value use two moving pointers into left half to count prefix sums in `[P[j]-upper, P[j]-lower]`, then merge normally.
- **Reuse / where else:** inversion counting (493), range counting on subarrays, order statistics, offline counting.
- **Rust twist:** `Vec<i64>` necessary (sum can exceed i32); `Vec<i64>` temp buffer ping-pong; careful `i/j` boundaries; avoid `i32` overflow.
- **C / Python difference:** C prefix sums/prod overflow risk; Python ints safe; merge sort O(n log n) needed vs O(n²).

### 35. 0329. Longest Increasing Path in a Matrix (`p0329_longest_increasing_path_in_a_matrix`)
- **Pattern:** DAG longest path via Kahn topological sort (or memoized DFS).
- **Hints:** Orient edge from smaller value to larger neighbor; compute outdegree (or indegree) per cell and peel layers with a queue, tracking number of layers = longest path. Alternatively DFS memoizes `1+max(dfs(neighbor))` for larger neighbors.
- **Reuse / where else:** longest chain in DAGs, dependency critical path, grid path with strict order constraints.
- **Rust twist:** Flatten grid indices to `usize`; `VecDeque`, degree arrays; recursive DFS needs `memo: Vec<Vec<i32>>` and `&mut` borrow management (index-based access avoids conflicts).
- **C / Python difference:** C recursion depth risk; Python `lru_cache` convenient; Kahn iterative is stack-safe everywhere.

### 36. 0332. Reconstruct Itinerary (`p0332_reconstruct_itinerary`)
- **Pattern:** Eulerian path (Hierholzer) with lexical tie-breaking.
- **Hints:** Treat airports as nodes, tickets as directed edges. Sort adjacency destinations in reverse so popping from the back gives lexicographically smallest choice. DFS consumes edges, appends airport on postorder, then reverse the result.
- **Reuse / where else:** Euler trails/circuits, itinerary/route planning, graph edge consumption, dependency order reconstruction.
- **Rust twist:** `HashMap<String, Vec<String>>` sorted ascending then `.pop()` from end; use `entry().or_default()`; recursive DFS depth may be large — iterative stack variant safer; clone strings or use indices.
- **C / Python difference:** C string maps AVL/hash + sorting; Python `defaultdict(list)` + `heapq`/sort; Rust HashMap + sort is concise but string ownership matters.

### 37. 0336. Palindrome Pairs (`p0336_palindrome_pairs`)
- **Pattern:** Hash map of reversed words + split prefix/suffix around palindromic parts.
- **Hints:** Store each word's reverse mapped to index. For each word, split at every position: if the prefix is a palindrome and the reversed suffix is in map, form a pair; mirror condition for the other side (suffix palindrome + reversed prefix). Handle empty strings carefully.
- **Reuse / where else:** palindrome decomposition, dictionary word pairing, string hashing for lookup, spell/word game matching.
- **Rust twist:** `HashMap<String, usize>`; avoid checking `i != j` wrongly — use index checks; byte slices for palindrome check; handle duplicates/empty strings.
- **C / Python difference:** C custom hash maps + substring handling harder; Python dict + slicing very concise (O(total length²) slicing); same hashing idea.

### 38. 0352. Data Stream as Disjoint Intervals (`p0352_data_stream_as_disjoint_intervals`)
- **Pattern:** Ordered interval map with merge.
- **Hints:** Keep `BTreeMap<start, end>` of disjoint intervals. To add `v`: find predecessor/successor intervals that overlap or touch `v`, merge them, remove them, insert merged interval. Converting back: collect `[start,end]` in order.
- **Reuse / where else:** interval union/merge (56, 57, 715), scheduling, calendar/range management, memory allocator free-range tracking.
- **Rust twist:** `BTreeMap` range operations: `range(..=v).next_back` for predecessor and `range(v..).next` for successor; carefully handle mutable removal while iterating by collecting keys to remove.
- **C / Python difference:** C lacks ordered map: use balanced tree/manual sorted array or linked interval list; Python needs `sortedcontainers` (non-std) or bisect list; Rust std `BTreeMap` is ideal.

### 39. 0354. Russian Doll Envelopes (`p0354_russian_doll_envelopes`)
- **Pattern:** Sort + LIS with patience sorting (binary search).
- **Hints:** Sort envelopes by width ascending; for equal width sort height **descending** so a single doll can't use two same-width envelopes. Then find the length of the strictly increasing subsequence of heights using `tails` and binary search (`lower_bound`).
- **Reuse / where else:** 2D dominance chains, box stacking, scheduling/interval nesting, longest increasing subsequence variants.
- **Rust twist:** `sort_by(|a,b| a[0].cmp(&b[0]).then(b[1].cmp(&a[1])))`; `tails: Vec<i32>`, `partition_point` or custom binary search; duplicates handled with lower_bound.
- **C / Python difference:** C qsort comparator with tie-break; Python `bisect_left`; Rust's `sort_by` and `partition_point` are ergonomic and fast.

### 40. 0381. Insert Delete GetRandom O(1) — Duplicates allowed (`p0381_insert_delete_getrandom_o1_duplicates_allowed`)
- **Pattern:** Dense array + value→index-set map + swap-with-last deletion.
- **Hints:** Store values in `vals`; map each value to the set of positions. Insert appends and records index; remove swaps target index with last element, updates moved value's index set, pops. `get_random` picks a uniform index from `vals` using a PRNG.
- **Reuse / where else:** O(1) randomized collections, slot allocation/deallocation, reservoir-style sampling, bid/order books with position maps.
- **Rust twist:** `get_random(&self)` cannot mutate `rng` directly without interior mutability — `Cell<u64>` with a xorshift PRNG works (no external `rand` crate); `HashSet<usize>` per value; swap-remove carefully when moving the last element whose index is the removed one.
- **C / Python difference:** C needs hash map of sets or linked position sets; Python `random.choice` and `defaultdict(set)` make it simple; Rust's `Cell` + deterministic PRNG is the idiomatic no-crate solution.

### 41. 0403. Frog Jump (`p0403_frog_jump`)
- **Pattern:** DFS/DP with state `(stone_index, last_jump)`; reachable jump sets per stone.
- **Hints:** Map stone positions to indices. For each stone maintain a set of jumps that reached it (start `{0}` at stone 0 or `{1}` from first stone). From `(i,k)` try `k-1,k,k+1` if next stone exists; return true if last stone reached. Use memoization/BFS sets to avoid revisiting pairs.
- **Reuse / where else:** state-dependent path search, jump games, dynamic graph exploration with history, token state.
- **Rust twist:** `HashMap<usize, HashSet<i32>>` or `Vec<HashSet<i32>>` with memo; stone positions `i32`, jump lengths included; avoid recursion blow-up (BFS/DFS stack) and borrow conflicts (`entry` API).
- **C / Python difference:** C sets need custom structures; Python `set` of tuples very concise; Rust `HashSet` + map per stone.

### 42. 0407. Trapping Rain Water II (`p0407_trapping_rain_water_ii`)
- **Pattern:** Boundary flood-fill with a min-heap (like Dijkstra/minimax).
- **Hints:** Push all border cells into a min-heap keyed by height and mark visited. Pop the lowest boundary cell; for each unvisited neighbor, water added is `max(0, current_height - neighbor_height)`; push neighbor with height `max(current_height, neighbor_height)` (it becomes new boundary).
- **Reuse / where else:** 2D trapping/volume, minimax path, flood fill with priority, watershed algorithms.
- **Rust twist:** `BinaryHeap<Reverse<(i32, usize, usize)>>` tuple ordering; flattened grid indices; visited `Vec<Vec<bool>>`; use `i32` heights.
- **C / Python difference:** C own heap + visited array; Python `heapq`; same algorithm; Rust tuple heap is convenient with `Reverse`.

### 43. 0410. Split Array Largest Sum (`p0410_split_array_largest_sum`)
- **Pattern:** Binary search on answer + greedy feasibility.
- **Hints:** Lower bound = max element, upper = sum. For candidate maximum `mid`, greedily accumulate subarray sums and count segments; feasible if count ≤ k (representable with positive ints). Binary search minimum feasible `mid`.
- **Reuse / where else:** minimax partitioning, load scheduling, painter's partition, capacity planning, binary search on monotone predicate.
- **Rust twist:** Use `i64` prefix sums/sums to avoid overflow; `lo..=hi` binary search with `mid` and early return; O(n log sum).
- **C / Python difference:** C overflow matters; Python ints safe; in both, greedy check is O(n) and binary search ~log(sum).

### 44. 0432. All O`one Data Structure (`p0432_all_oone_data_structure`)
- **Pattern:** Count buckets + ordered set of buckets + key→count map.
- **Hints:** Maintain bucket per count holding keys with that count; need O(1) to get min/max count. Use a doubly linked list of buckets ordered by count with min/max pointers, moving keys between adjacent buckets on inc/dec. Track unique non-empty buckets for max/min.
- **Reuse / where else:** frequency-based scheduling/LFU variants, ordered counters, priority grouping.
- **Rust twist:** `HashMap<String, usize>` counts + `BTreeMap<usize, HashSet<String>>` buckets is simpler and O(log distinct) per op (still fast); constant-time version needs manual linked-list buckets in an arena (`Vec<Node>`), avoiding `Rc<RefCell>` overhead.
- **C / Python difference:** C manual doubly linked nodes/maps; Python OrderedDict/dict buckets easy; Rust `BTreeMap` fallback trades strict O(1) for much cleaner safe code (LeetCode accepts).

### 45. 0440. K-th Smallest in Lexicographical Order (`p0440_k_th_smallest_in_lexicographical_order`)
- **Pattern:** Prefix-tree counting/stepping.
- **Hints:** Treat numbers 1..n as a 10-ary trie. To find the k-th, start at prefix `cur=1`, compute how many numbers lie in the subtree rooted at `cur` (walk from `cur` to `cur+1` counting steps). If k fits in subtree, descend `cur*=10`; else `cur+=1`, k-=count. Repeat.
- **Reuse / where else:** lexicographic rank/order statistics, trie counting without building trie, pagination/autocomplete ranking.
- **Rust twist:** Use `i64` for `cur`, `next`, `steps` to avoid overflow while multiplying by 10; cast k; O(log n * log n)? O(log n) digits.
- **C / Python difference:** C 64-bit overflow safety; Python arbitrary ints; same prefix count formula.

### 46. 0460. LFU Cache (`p0460_lfu_cache`)
- **Pattern:** Hash map key→node + per-frequency buckets (doubly linked lists) + min frequency.
- **Hints:** Each cache node stores key, value, freq with prev/next links; buckets map freq→list; access moves node to freq+1 bucket and updates min_freq; eviction pops LRU (tail/head depending direction) from min_freq bucket; capacity full handling.
- **Reuse / where else:** caching/eviction policies, rate-limit buckets, ordered FIFO with priority levels, memory management.
- **Rust twist:** Avoid `Rc<RefCell<>>` graph pain by using index-based arena (`Vec<Node>`, `usize` prev/next) or `Arc<Mutex>` (slow). Index-linked lists are fastest and safe-ish with careful code.
- **C / Python difference:** C pointer linked lists + hash maps; Python `OrderedDict`/dict buckets easy; Rust arena technique is the hard part — a great ownership exercise.

### 47. 0472. Concatenated Words (`p0472_concatenated_words`)
- **Pattern:** Trie/word-break DP over words sorted by length.
- **Hints:** Sort words by length ascending. Insert each word into a trie **after** querying it: query whether current word can be split into ≥2 earlier (shorter) words via DFS/DP using trie terminals; if not, insert it. Larger words can reuse shorter compounds.
- **Reuse / where else:** dictionary segmentation, compound word detection, autocomplete built incrementally, grammar parsing.
- **Rust twist:** Build trie nodes with children `HashMap<u8, usize>` or `[i32;26]`; index-based traversal; DP array length m+1 for split check; avoid borrowing trie while mutating (query, then insert).
- **C / Python difference:** C trie pointers/dynamic nodes; Python dict trie + `lru_cache`; both benefit from sorted-by-length incremental insertion.

### 48. 0480. Sliding Window Median (`p0480_sliding_window_median`)
- **Pattern:** Ordered multiset via two halves (`BTreeMap` counts) or two heaps with lazy deletion.
- **Hints:** Maintain lower half and upper half with sizes balanced; median from max of lower (odd) or average of max lower + min upper (even). Insert/remove window values, rebalance sizes by moving extreme elements between maps; counts in `BTreeMap` allow duplicates and O(log n) min/max via `first_key_value`/`last_key_value`.
- **Reuse / where else:** streaming/rolling quantiles, median filters, load balancing with weighted medians, order-statistics in fixed windows.
- **Rust twist:** `BTreeMap<i32, usize>` counts; `last_key_value()`/`first_key_value()` (or `iter().next_back()`); remove key when count reaches 0; avoid O(n) shifts of sorted vectors.
- **C / Python difference:** C needs order-stat tree or heaps with deletion tracking; Python `sortedcontainers` is third-party, stdlib uses heaps+lazy deletion or sorted list (O(n) inserts); Rust std `BTreeMap` gives clean O(log n) all around.

### 49. 0493. Reverse Pairs (`p0493_reverse_pairs`)
- **Pattern:** Modified merge sort counting pairs while merging.
- **Hints:** During merge of left/right sorted halves, count pairs `nums[i] > 2 * nums[j]` using a pointer `i` that only moves forward for each `j` (both halves sorted). Then merge normally. Recursion depth log n.
- **Reuse / where else:** inversion counting, range-sum counts, dominance counting, CDQ divide and conquer, merge-based counting.
- **Rust twist:** Cast to `i64` before `2 * nums[j]`/`nums[i]` comparison to avoid overflow; use auxiliary `Vec<i64>` and merge function; avoid repeated allocations per recursion.
- **C / Python difference:** C signed overflow UB; Python big ints safe; same O(n log n) with Python recursion overhead.

### 50. 0546. Remove Boxes (`p0546_remove_boxes`)
- **Pattern:** Interval DP with an extra `k` (same-colored boxes attached to the right/left).
- **Hints:** Compress consecutive equal colors to avoid redundant states. Define `solve(l, r, k)` = max points for `boxes[l..=r]` with `k` extra boxes equal to `boxes[r]` adjacent to the right. Either remove the group now: `(k+1)^2 + solve(l, r-1, 0)`, or if an earlier `i` has same color, merge: `solve(l, i, k+1) + solve(i+1, r-1, 0)`.
- **Reuse / where else:** removal games, palindrome removal, interval DP with run-length compression (strange printer 664), burst balloons (312).
- **Rust twist:** Memoization with 3D `Vec` too large for n=100? Compressed states + `HashMap<(usize,usize,usize), i32>` or 3D vec sized to actual compressed n; recursion depth modest; use indices not slices in memo keys.
- **C / Python difference:** C needs hash table for memo or 3D array; Python `@lru_cache` with tuple is very handy; Rust `HashMap` similar; state count can be large so compression matters.

### 51. 0552. Student Attendance Record II (`p0552_student_attendance_record_ii`)
- **Pattern:** State-machine DP (6 states) over days.
- **Hints:** Track `(number of A's, trailing consecutive L's)` where A∈{0,1}, L∈{0,1,2}. Transitions per day: add P (resets L, same A), L (if L<2), A (if A==0). Sum all states after n days mod 1e9+7.
- **Reuse / where else:** counting strings avoiding patterns, automaton DP, matrix exponentiation for huge n, constrained sequence counting.
- **Rust twist:** Use `i64` states or `[i64;6]`, `% MOD` each step; iterate n up to 1e5; transitions can be written manually to avoid bugs.
- **C / Python difference:** C int mod needs `long long` products? only additions here; Python simple; same logic; LLVM/Rust i32 could overflow without mod each step.

### 52. 0564. Find the Closest Palindrome (`p0564_find_the_closest_palindrome`)
- **Pattern:** Construct candidate palindromes from mirrored prefix neighbors and handle boundary lengths.
- **Hints:** Given n as string, take first half (including middle if odd), mirror it to form candidate; also consider prefix ±1 mirrored. Include special candidates `10^len + 1` and `10^(len-1) - 1` (e.g., 999, 1001) to cover length changes. Pick candidate minimizing absolute difference (excluding n itself); tie choose smaller.
- **Reuse / where else:** next/previous palindromic number, string-number mirroring, nearest lexicographic structure.
- **Rust twist:** Use `u128`/`i64` carefully: n can be up to 1e18; candidates may overflow `i64` in operations like `10^18`, use `u64`/string or `i128`; parse/format and compare by absolute diff (`i128`). Alternatively work as strings and compare length lexicographically to avoid overflow.
- **C / Python difference:** C needs 128-bit or string arithmetic; Python auto-big ints makes candidates easy; Rust should use `i128` for safety.

### 53. 0587. Erect the Fence (`p0587_erect_the_fence`)
- **Pattern:** Andrew's monotone chain convex hull keeping collinear points.
- **Hints:** Sort points lexicographically. Build lower hull: while last two points and new point make a non-left turn (cross product < 0 or ≤0 depending on collinearity), pop. Build upper hull symmetrically. Include collinear points on the boundary (use `< 0` pop vs `<= 0` for excluding interior collinear). Deduplicate endpoints.
- **Reuse / where else:** convex hull, computational geometry, collision boundaries, polygon simplification.
- **Rust twist:** Cross product `(b-a)×(c-a)` in `i64`/`i128` to avoid overflow; `Point` struct tuple; sort via `sort_by`; `dedup`; avoid returning duplicate start points.
- **C / Python difference:** C qsort + long long cross; Python tuples/cmp; Rust iterators and `sort_by` concise; beware Java-style `i32` overflow for coordinates up to 100 (fine) but general needs i64.

### 54. 0600. Non-negative Integers without Consecutive Ones (`p0600_non_negative_integers_without_consecutive_ones`)
- **Pattern:** Digit DP / Fibonacci counting on bits.
- **Hints:** Count numbers `≤ num` with no adjacent 1 bits. Precompute `fib[k]` = number of valid bit strings of length k. Scan bits MSB→LSB; whenever a bit is 1, add `fib[remaining]` for placing 0 here and finishing freely, then if previous bit was also 1 stop; otherwise continue. Add 1 at end for the number itself.
- **Reuse / where else:** digit DP with tight constraints, forbidden-pattern counting, automaton on bits, counting binary strings.
- **Rust twist:** Bit tests with `(num >> i) & 1`, `u64`/i64; fib values can exceed i32 (answer up to num) use `i64`/`u32`; careful length/bit count.
- **C / Python difference:** C bit shifts on signed ints are tricky at bit 31; use unsigned; Python bit ops natural; Rust use `u32/u64` and mask.

### 55. 0632. Smallest Range Covering Elements from K Lists (`p0632_smallest_range_covering_elements_from_k_lists`)
- **Pattern:** K-way merge with min-heap tracking current range.
- **Hints:** Push `(value, list_index, element_index)` for each list's first element; maintain `current_max`. Repeatedly pop smallest; update best range `[smallest, current_max]`; push next element from same list updating max; stop when one list is exhausted.
- **Reuse / where else:** merging sorted streams, covering ranges across sources, event correlation, k-way merge patterns.
- **Rust twist:** `BinaryHeap<Reverse<(i32,usize,usize)>>`; tuples need `Ord` (derived lexicographically); use `*` to read; track max `i32`; O(total log k).
- **C / Python difference:** C heap struct array; Python `heapq` tuples; Rust `Reverse` tuple is clean.

### 56. 0664. Strange Printer (`p0664_strange_printer`)
- **Pattern:** Interval DP on turns.
- **Hints:** `dp[i][j]` = min turns to print `s[i..=j]`. Base `dp[i][i]=1`; default `dp[i][j]=dp[i+1][j]+1` (print s[i] separately). If `s[k]==s[i]` for some `k` in i+1..=j, merge s[i] with s[k]'s print: `dp[i][j] = min(dp[i][j], dp[i+1][k-1] + dp[k][j])`.
- **Reuse / where else:** interval DP, string painting/compression, remove boxes (546) variant, matrix chain-like optimization.
- **Rust twist:** `Vec<Vec<i32>>` n≤100; compute by increasing length; bytes indexing.
- **C / Python difference:** Same DP; C 2D fixed array possible for n small; Python nested lists; Rust Vec<Vec<i32>> fine.

### 57. 0679. 24 Game (`p0679_24_game`)
- **Pattern:** Backtracking pairwise reduction.
- **Hints:** Choose any pair of current numbers, replace with results of `a+b, a-b, b-a, a*b, a/b, b/a` (skip invalid/duplicate), recurse on n-1 numbers. Base case one number: check `|x-24| < 1e-6`.
- **Reuse / where else:** expression search, arithmetic puzzles, combining operations with precedence, game-state search.
- **Rust twist:** `Vec<f64>`, remove/insert back or clone small Vec; epsilon compare due floating division; dedupe results optional pruning; small state so simple recursion fine.
- **C / Python difference:** C `double` math/recursion with arrays; Python floats + list ops; same exponential (small constant).

### 58. 0685. Redundant Connection II (`p0685_redundant_connection_ii`)
- **Pattern:** Case analysis + DSU cycle detection on a directed graph with one extra edge.
- **Hints:** Find any node with indegree 2 (two candidate parent edges). If none, the redundant edge is the first edge closing an undirected cycle (DSU). If there is one, try removing each candidate edge in reverse order; removing the correct redundant edge leaves a valid rooted tree (DSU detects a cycle among remaining edges); return first candidate whose removal makes DSU acyclic / connected.
- **Reuse / where else:** DSU cycle detection, functional graph/extra-edge debugging, incremental connectivity, redundancy detection.
- **Rust twist:** DSU with parent + rank/size arrays, path compression; edge list `Vec<Vec<i32>>` from LeetCode API; careful use of `usize`; two candidates handled explicitly.
- **C / Python difference:** C same arrays; Python DSU class concise; check candidate logic carefully in all languages.

### 59. 0689. Maximum Sum of 3 Non-Overlapping Subarrays (`p0689_maximum_sum_of_3_non_overlapping_subarrays`)
- **Pattern:** Prefix/suffix best window sums + middle window enumeration.
- **Hints:** Compute sums of all length-k windows. Precompute `bestLeft[i]` = max sum of a length-k window starting at ≤ i (with earliest index tie-break) and `bestRight[i]` analogously. For each middle window start `j` (k..=n-2k), combine left best before j, middle, right best after j; choose lexicographically smallest indices on ties.
- **Reuse / where else:** fixed-length window selection, segmentation into k pieces, prefix/suffix DP for non-overlapping intervals.
- **Rust twist:** `Vec<i64>` sums; indices `usize`; tie-breaking by earliest start; avoid negative underflow in ranges.
- **C / Python difference:** Same arrays; Python lists; C 64-bit sums safe (values up to 1e4, n large maybe sum >2^31 → i64).

### 60. 0691. Stickers to Spell Word (`p0691_stickers_to_spell_word`)
- **Pattern:** Bitmask DP / BFS over subsets of target characters.
- **Hints:** Represent target characters as bits (up to 15 distinct chars). For each sticker compute its useful multiset against target; from a state mask, applying each sticker greedily covers as many remaining target characters as possible (sticker chars consumed in order); BFS/DP levels to full mask. Preprocess duplicates/prune.
- **Reuse / where else:** set cover / bitmask DP, resource covering, search over combinations, state compression with small universe.
- **Rust twist:** `u32` masks, `[u32; 26]` counts; BFS `VecDeque`/array distance over `1<<m` (≤32768 states) or DFS memo; avoid recomputing sticker transitions for every state if slow.
- **C / Python difference:** C bit operations/arrays; Python ints as masks + BFS; Rust `u32` good, watch state size `1usize << m`.

### 61. 0715. Range Module (`p0715_range_module`)
- **Pattern:** Ordered disjoint interval map (`BTreeMap<start, end>` half-open).
- **Hints:** `add(l,r)`: find intervals overlapping or touching `[l,r)`, merge into one; `query(l,r)`: find predecessor interval and check it covers both; `remove(l,r)`: find overlapping intervals, split into left/right remnants and reinsert. Use BTreeMap keys.
- **Reuse / where else:** interval union/removal, range allocators, calendar/free lists, firewall rule ranges.
- **Rust twist:** `BTreeMap::range`, predecessor via `range(..=l).next_back()`; collect keys to modify before mutating; half-open endpoint conventions prevent off-by-one.
- **C / Python difference:** C manual tree/sorted array; Python without sortedcontainers uses bisect lists (O(n) shifts) or custom treap; Rust BTreeMap built-in is pleasant.

### 62. 0719. Find K-th Smallest Pair Distance (`p0719_find_k_th_smallest_pair_distance`)
- **Pattern:** Binary search on distance + two-pointer counting.
- **Hints:** Sort array. For candidate distance `d`, count pairs with `arr[j]-arr[i] <= d` using a sliding left pointer `i` (monotone in j). Binary search smallest `d` where count ≥ k. Range `[0, arr[n-1]-arr[0]]`.
- **Reuse / where else:** order-statistic on pairwise differences, binary search on answer, sliding window counting, clustering radius.
- **Rust twist:** `i64` for difference if values could span; sort then two pointers; count as `i64`/`usize` to avoid overflow; standard binary search loop.
- **C / Python difference:** C sort + two pointers; Python sort + loop; Python `bisect` alternative count via `bisect_right(arr, arr[i]+d)`.
  
### 63. 0726. Number of Atoms (`p0726_number_of_atoms`)
- **Pattern:** Parsing with stack of atom-count maps.
- **Hints:** Scan formula: parse element (uppercase + lowercase letters), optional count digits; on `(` push a fresh count map; on `)` pop map, parse multiplier, merge multiplied counts into enclosing map. Finally sort atom names lexicographically and format `atom + count` (omit count 1).
- **Reuse / where else:** parsing nested structures, chemical formula evaluation, scope/combined-count aggregation, expression JSON-like composition.
- **Rust twist:** Stack of `HashMap<String, i32>` or `BTreeMap` (sorted output easier); byte indexing with ASCII checks (`is_ascii_uppercase`); parse numbers while digits; careful ownership when merging `HashMap` (`for (k,v) in popped`).
- **C / Python difference:** C string/map manual; Python regex + stack convenient; Rust bytes parsing explicit but robust.

### 64. 0730. Count Different Palindromic Subsequences (`p0730_count_different_palindromic_subsequences`)
- **Pattern:** Interval DP with inclusion-exclusion on matching endpoints.
- **Hints:** `dp[i][j]` counts non-empty distinct palindromic subsequences in `s[i..=j]`. If `s[i]==s[j]`: if no same char inside, `dp=2*dp[i+1][j-1]+2`; if one occurrence `mid`, `dp=2*dp[i+1][j-1]+1`; if ≥2, `dp=2*dp[i+1][j-1]-dp[first+1][last-1]`. If unequal: `dp[i][j]=dp[i+1][j]+dp[i][j-1]-dp[i+1][j-1]`. Mod 1e9+7.
- **Reuse / where else:** distinct subsequences, palindrome counting variants, inclusion-exclusion interval DP (647/516? check).
- **Rust twist:** Use `i64` intermediates then modulo before storing to avoid negative; `Vec<Vec<i64>>`; byte comparisons; find next/prev same char arrays for O(1).
- **C / Python difference:** C modular arithmetic needs care with negatives/overflow; Python `%` handles negative nicely; Rust use `rem_euclid` or add mod before `%`.

### 65. 0732. My Calendar III (`p0732_my_calendar_iii`)
- **Pattern:** Dynamic segment tree with lazy range add/max, or endpoint difference map.
- **Hints:** Each booking adds +1 over half-open interval `[l,r)`. Need global maximum overlap after each. Use dynamic segment tree over coordinates up to 1e9 storing max and lazy add, or coordinate-compress all endpoints offline / use BTreeMap difference points and recompute prefix sums (small number of ops ≤400 → even O(n) per query fine, but learn the general structure).
- **Reuse / where else:** meeting-room overlap counting, range add/max queries, sweep line/calendar conflict detection, resource reservation.
- **Rust twist:** Dynamic segment tree nodes in `Vec<Node>` with child indices; `i32` bounds; or compress offline with BTreeMap; beware recursion depth (~30 only).
- **C / Python difference:** C manual node/array pool; Python dict-based segment tree or sorted endpoints; Rust Vec arena nice.

### 66. 0741. Cherry Pickup (`p0741_cherry_pickup`)
- **Pattern:** Two simultaneous walkers DP over step `t` and rows `r1, r2`.
- **Hints:** Instead of going and returning, simulate two paths moving forward simultaneously from `(0,0)` to `(n-1,n-1)` in `2n-2` steps; at step `t`, row determines column `c=t-r`. DP over `(r1,r2)` maximizing collected cherries (avoid double-count when same cell). Return 0 if unreachable.
- **Reuse / where else:** two-agent grid collection, cherry pickup II (1463), path DP with synchronized steps, dimension reduction from coordinates to time+row.
- **Rust twist:** Memoization `HashMap<(usize,usize),(usize,usize)>` or bottom-up 2D vectors; recursion depth 2n; use `i32::MIN/4` for unreachable; iterate transitions 4 combos; `n<=50` allows 3D DP.
- **C / Python difference:** C recursion + memo array or nested loops; Python `lru_cache` on `(t,r1,r2)` very concise; Rust iterative/memo HashMap.

### 67. 0765. Couples Holding Hands (`p0765_couples_holding_hands`)
- **Pattern:** Greedy swaps / DSU over couple pairs.
- **Hints:** `row` is permutation where couples are `(2k,2k+1)`. For each pair of seats `(2i,2i+1)`, if occupants aren't a couple, swap the partner of `row[2i]` into seat `2i+1` and count++. Maintain `position[person]` for O(1) lookups.
- **Reuse / where else:** permutation sorting with swaps, matching/union-find on pairs, minimum swaps to group partners, seating/assignment fixes.
- **Rust twist:** `Vec<usize>` position map; `person / 2` for couple id, partner `p ^ 1` via XOR trick; keep swaps straightforward; `usize` index math.
- **C / Python difference:** C arrays; Python list/dict; XOR partner trick language-agnostic.

### 68. 0778. Swim in Rising Water (`p0778_swim_in_rising_water`)
- **Pattern:** Minimax Dijkstra (min-heap by max elevation) or binary search + BFS.
- **Hints:** State cost = minimum possible maximum elevation along path. Use min-heap of `(cost, r, c)`; when popping, if target reached return cost; relax neighbor with `new_cost = max(cost, grid[nr][nc])`. Or binary search time T and check reachability with cells ≤T (DSU/BFS).
- **Reuse / where else:** bottleneck paths, minimum time to traverse terrain, graph minimax, grid flood.
- **Rust twist:** `BinaryHeap<Reverse<(i32, usize, usize)>>`; visited/dist `Vec<Vec<i32>>`; flatten grid for speed; compare pop cost to target.
- **C / Python difference:** C own heap; Python heapq + grid loops; Rust `Reverse` tuple heap standard.

### 69. 0803. Bricks Falling When Hit (`p0803_bricks_falling_when_hit`)
- **Pattern:** Reverse-time processing with DSU.
- **Hints:** Mark all bricks hit at least once as removed. Build DSU of remaining bricks (`1`s) connected to a virtual "roof" node (top row connected to roof); count stable bricks. Process hits in reverse: if brick was already 0 from multiple hits, add 0 to answer; when restoring a brick to 1, connect it to roof/neighbor bricks, and count newly connected bricks (difference in stable count) as fallen bricks for that hit forward-time. Answer reverse order.
- **Reuse / where else:** dynamic connectivity under deletions (offline reverse DSU), percolation/clustering, offline graph problem solving.
- **Rust twist:** DSU with `parent`, `size`, and `roof` count; avoid integer overflow; grid modified; process hits counts via `HashMap` or 2D hit counter; `Vec` grid; careful duplicate hits.
- **C / Python difference:** C arrays/DSU; Python DSU class; Rust Vec/DSU; reverse-DSU is a classic "hard" idiom.

### 70. 0815. Bus Routes (`p0815_bus_routes`)
- **Pattern:** BFS over bus routes/stops using stop→routes index.
- **Hints:** Build map stop→list of route indices. Start BFS from all routes containing `source` (level 1); each level expands all stops of current routes, and for each stop enqueue routes containing it that are unvisited; if `target` encountered return level. Track visited routes to avoid repeats.
- **Reuse / where else:** hypergraph BFS, two-mode graph traversal, public transit routing, bipartite incidence graphs.
- **Rust twist:** `HashMap<i32, Vec<usize>>`; `VecDeque<usize>` route queue; `Vec<bool>` visited routes; use route sets directly; stop target check during expansion; memory O(routes*avg stops).
- **C / Python difference:** C hash map/list; Python defaultdict; same; Rust HashMap/BFS clean.

### 71. 0818. Race Car (`p0818_race_car`)
- **Pattern:** BFS on `(position, speed)` (or DP for target steps).
- **Hints:** State `(pos, speed)` with operations `A` (pos += speed; speed *= 2) and `R` (speed = -speed.signum()). BFS by instruction count from `(0,1)`; keep visited states and prune positions/speeds far beyond target (e.g., |pos| > 2*target + some margin or |speed| large) to avoid infinite expansion.
- **Reuse / where else:** shortest path in infinite state spaces, control/planning BFS, DP over instruction sequences, game move search.
- **Rust twist:** `VecDeque<(i32,i32)>`, `HashSet<(i32,i32)>`; `speed.signum()` returns -1/0/1; use bounds/pruning; no recursion. For DP alternative, sequence of A runs between reversals.
- **C / Python difference:** C custom hash set; Python set of tuples simple and fast enough with pruning; same state-space idea.

### 72. 0827. Making A Large Island (`p0827_making_a_large_island`)
- **Pattern:** Connected components labeling + neighbor component-id union sum.
- **Hints:** First DFS/BFS all existing 1-components, assign each cell a component id and store component sizes. If no zeros exist, answer is n². Otherwise for each 0 cell, gather distinct neighboring component ids, candidate size = 1 + sum(sizes); take max.
- **Reuse / where else:** grid DSU/component labeling, flood-fill metrics, connected component merging, image region analysis.
- **Rust twist:** `Vec<Vec<usize>>` id grid (0 for none), component sizes `Vec<usize>`; DFS/BFS iterative; dedupe neighbor ids (small array or HashSet); `n<=500` avoid huge allocations per cell.
- **C / Python difference:** C manual stack/queue arrays; Python set of neighbor ids; Rust `Vec` stack and small `HashSet` or fixed array dedupe.

### 73. 0828. Count Unique Characters of All Substrings of a Given String (`p0828_count_unique_characters_of_all_substrings_of_a_given_string`)
- **Pattern:** Contribution combinatorics using previous/next occurrences.
- **Hints:** Each character at index `i` contributes to substrings where it is unique: choose start in `(prev[i], i]` and end in `[i, next[i])`; count = `(i - prev[i]) * (next[i] - i)`. Sum over all i (use `i64`). Compute prev/next for each char with arrays.
- **Reuse / where else:** contribution counting, distinct elements in subarrays, last-occurrence sliding tricks, combinatorics on strings.
- **Rust twist:** `Vec<i64>`/`i64` result; track last positions with `[i32; 128]` or `[usize; 26]`; `i64` multiplication avoids overflow (result up to n² ~ 1e10).
- **C / Python difference:** C must use `long long` for product (n=1e5 → 1e10 > i32); Python ints safe; algorithm O(n).

### 74. 0854. K-Similar Strings (`p0854_k_similar_strings`)
- **Pattern:** BFS over string states, only swap at first mismatch.
- **Hints:** For current string, find first index `i` where `cur[i] != target[i]`; try swapping `i` with every later `j` where `cur[j] == target[i]` and `cur[j] != target[j]` (only useful swaps). BFS levels until `cur == target`; visited set dedupes. Prune swaps that fix nothing.
- **Reuse / where else:** permutation sorting, minimal swaps with duplicates, state-space search with heuristic pruning, string transformation puzzles.
- **Rust twist:** Work with `Vec<u8>` (bytes) and mutate/swap back for recursion or clone strings (small n≤20); `HashSet<String>` visited; BFS `VecDeque<String>`; `chars` ASCII. Avoid infinite/duplicate states.
- **C / Python difference:** C char arrays + custom hash set; Python strings/sets easy but BFS state copies; Rust `Vec<u8>` swaps and String conversions clean.

### 75. 0862. Shortest Subarray with Sum at Least K (`p0862_shortest_subarray_with_sum_at_least_k`)
- **Pattern:** Prefix sums + monotonic deque of candidate starts.
- **Hints:** Prefix `P[0]=0, P[i+1]=P[i]+nums[i]` as `i64`. Maintain deque of indices with increasing prefix sums: while `P[j] - P[deque.front] >= k`, update answer and pop front; while back prefix ≥ current prefix, pop back (dominated); push current index.
- **Reuse / where else:** shortest subarray constraint, sliding-window with negative numbers, monotonic queue optimization, stock/queue DP.
- **Rust twist:** `Vec<i64>` prefix; `VecDeque<usize>`; i64 needed because k/nums sums may overflow i32; no binary search.
- **C / Python difference:** C 64-bit sums + array deque; Python deque; same.

### 76. 0864. Shortest Path to Get All Keys (`p0864_shortest_path_to_get_all_keys`)
- **Pattern:** BFS over state `(r, c, key_mask)`.
- **Hints:** Map keys `a..f` to bits. Starting state includes mask 0; move 4 dirs; walls blocked; locked doors block unless key bit set; collecting key ORs bit. Visited set per `(r,c,mask)`. Return steps when mask == fullMask. At most `6` keys → 64 masks.
- **Reuse / where else:** state-space BFS with inventory/flags (bitmask), puzzle pathfinding, shortest path with collectibles.
- **Rust twist:** `VecDeque<(usize,usize,u8)>` or pack state `usize`; `HashSet<usize>` visited; bit shifts `1u8 << (b - b'a')`; grid rows bytes; check doors `b'A'..=b'F'`.
- **C / Python difference:** C arrays visited `[r][c][mask]`; Python set/queue; Rust HashSet or flattened bool vec.

### 77. 0871. Minimum Number of Refueling Stops (`p0871_minimum_number_of_refueling_stops`)
- **Pattern:** Greedy max-heap over reachable stations.
- **Hints:** Sort stations by position; drive with current `fuel`, push fuel of all stations reachable (`pos <= startFuel+fuel`) into max-heap; if destination unreachable, pop largest fuel and increment stops; if heap empty before destination, return -1. Repeat until destination reachable.
- **Reuse / where else:** interval covering with resources, maximize reach with limited refuels, greedy priority queues, task scheduling with deadlines/fuel.
- **Rust twist:** `BinaryHeap<i32>` max-heap; sort stations; `i64` for positions/fuel sums to avoid overflow; careful loop conditions; target can be 0.
- **C / Python difference:** C manual heap; Python heapq with negated fuels; Rust BinaryHeap natural max.

### 78. 0887. Super Egg Drop (`p0887_super_egg_drop`)
- **Pattern:** DP on number of moves and eggs (invert the usual DP).
- **Hints:** With `t` moves and `e` eggs, max floors deterministic = `f(t,e) = f(t-1,e-1) + f(t-1,e) + 1`. Build rows by moves; smallest `t` with `f(t,K) >= n` is answer. Binary search t or iterate until reaching n; alternatively 2D DP with monotone optimization.
- **Reuse / where else:** minimax decision trees, egg-dropping variants, thresholds/monotone DP, binomial coefficient sums (`sum C(t,i)`).
- **Rust twist:** `i64`/`i32` DP arrays; clamp sums to `n` to avoid overflow; K up to 100, n up to 10^4; binary search on t.
- **C / Python difference:** C `int` overflow avoided by clamping; Python ints safe; matrix DP O(K n log n) maybe; choose move-based recurrence.

### 79. 0895. Maximum Frequency Stack (`p0895_maximum_frequency_stack`)
- **Pattern:** Per-frequency stacks + value→frequency map.
- **Hints:** Keep `freq[value]`; for push, increment count `f` and append value to `stacks[f]`; track `max_freq`. For pop, take value from `stacks[max_freq]`, decrement its freq; if stack becomes empty decrement max_freq. Also maintain group-wise ordering by frequency.
- **Reuse / where else:** LRU-ish structures, frequency-indexed queues, priority scheduling, browser/event stacks.
- **Rust twist:** `Vec<Vec<i32>>` + `HashMap<i32,usize>`; resize stacks as needed; `pop()` and `max_freq` update; O(1) amortized.
- **C / Python difference:** C dynamic arrays/maps; Python lists/dicts; same.

### 80. 0902. Numbers At Most N Given Digit Set (`p0902_numbers_at_most_n_given_digit_set`)
- **Pattern:** Combinatorial digit counting (digit DP without tight state).
- **Hints:** Count valid numbers with fewer digits than `n`: `sum over length len of d^len` (if digits don't include 0? Leading zeros not allowed; digits set has no 0 per constraints, or handle). Then scan digits of `n` from left: for each position count choices `< digit_i` from digit set, multiply by `d^(remaining)`; if digit_i not in set stop; at end add 1 for n itself if valid.
- **Reuse / where else:** digit DP/counting numbers with digit sets, lexicographic counting, combinatorics on numerals.
- **Rust twist:** Convert `n` to string/bytes; digit set sorting/check via bool[10] or `contains`; `i64` powers; beware n=0 and leading zeros; return count as i32 but intermediate use i64.
- **C / Python difference:** C pow integers/overflow risk; Python ints; Rust `i64` with `.pow()` or manual multiply; check result fits i32.

### 81. 0913. Cat and Mouse (`p0913_cat_and_mouse`)
- **Pattern:** Retrograde analysis (game graph) with BFS propagation.
- **Hints:** States `(mouse, cat, turn)` where turn 0=mouse,1=cat. Terminal states: mouse at 0 → mouse wins (1); mouse == cat → cat wins (2). Compute outdegree for each state. Queue terminals; propagate backwards: when a predecessor sees a losing successor, it becomes winning for its mover; if all successors of a state are winning for opponent, it becomes losing. Default draw (0).
- **Reuse / where else:** game theory, retrograde analysis/chess endgames, solving infinite games on finite graphs, AND-OR graph search.
- **Rust twist:** Encode states `(m,c,turn)` in flat `Vec<i32>`/`Vec<Vec<...>>`; precompute reverse adjacency or iterate predecessors by undoing moves (neighbors from grid); use `VecDeque`; indices `usize`; outdegree arrays.
- **C / Python difference:** C large arrays/queues manual; Python arrays/lists + deque simple; Rust flat arrays + deque efficient; graph size ~2*50*50.

### 82. 0943. Find the Shortest Superstring (`p0943_find_the_shortest_superstring`)
- **Pattern:** Remove contained words + Held-Karp DP over subsets with overlap costs.
- **Hints:** Delete words that are substrings of others. Compute `overlap[i][j]` = max suffix of i matching prefix of j (not full remaining length). DP `dp[mask][last]` = shortest length/string covering mask ending at word last; transition append `words[next][overlap[last][next]..]`. Reconstruct from best full mask.
- **Reuse / where else:** shortest common superstring, TSP-style subset DP, sequence assembly (DNA), string overlap merging.
- **Rust twist:** n≤12 after dedup → `1<<n` masks; store predecessor and best length (`i32`) rather than full string per state for memory; after DP reconstruct via path; use `usize` mask; compare overlaps with `.starts_with`.
- **C / Python difference:** C 2D arrays/bitmask; Python DP lists heavy but n small; Rust vectors clear; reconstruct carefully.

### 83. 0968. Binary Tree Cameras (`p0968_binary_tree_cameras`)
- **Pattern:** Greedy bottom-up tree DFS with 3 states.
- **Hints:** Return state: 0 = node has camera, 1 = node covered, 2 = node needs cover. Push camera to parent of uncovered leaves; place cameras at parents of nodes needing cover; at root if needs cover add one. Count cameras placed.
- **Reuse / where else:** tree domination/vertex cover style, greedy tree DP, sensor placement, hierarchical monitoring.
- **Rust twist:** Tree nodes in LeetCode API use `Option<Rc<RefCell<TreeNode>>>`; need careful recursive borrow and state; avoid holding `Ref` across recursive calls (clone or use raw/arena representation). Return `(state,count)` or accumulate mutable count.
- **C / Python difference:** C raw pointers recursive DFS; Python objects recursion; Rust `Rc<RefCell>` borrow rules are the twist — use `borrow().left.clone()` handles before recursing.

### 84. 0975. Odd Even Jump (`p0975_odd_even_jump`)
- **Pattern:** Right-to-left DP + ordered map for next greater/smaller/equal elements.
- **Hints:** For each index i from right to left, odd jump requires reaching an index j>i with `A[j] >= A[i]` (smallest value, tie smallest index? Problem specifies smallest value then smallest index? Check: choosesthe smallest possible value greater/equal; LeetCode defines smallest value? Actually "smallest possible value" for odd and "largest possible value" for even? For odd jump: choose `A[j]` minimal among >= A[i]? Let's recall 975: odd jump: choose any index j>i where A[j] >= A[i] and A[j] is smallest such value; even jump: A[j] <= A[i] and largest such value. Then dp[i][0/1] whether can reach end from i with next jump odd/even. Need ordered map value→best index; handle duplicates (choose smallest index? If multiple same value, LeetCode definition? It says if multiple choices, choose smallest index? Hmm likely for both, if multiple equal values choose smallest index? Let's not over-specify; hint says use ordered map keyed by value storing qualifying index, handle equal values consistent with statement).
- **Reuse / where else:** next greater/smaller element variants, monotonic/ordered maps, success-path DP on sequences.
- **Rust twist:** `BTreeMap<i32, usize>`; queries `range(value..).next()` (smallest ≥) and `range(..=value).next_back()` (largest ≤); process right-to-left; for equal key handling, update map entry; `dp` arrays bools.
- **C / Python difference:** C needs balanced BST/coordinate compression + segment tree; Python without sortedcontainers can use bisect on sorted unique values plus Fenwick/segment tree; Rust `BTreeMap` is built-in and concise.

### 85. 0992. Subarrays with K Different Integers (`p0992_subarrays_with_k_different_integers`)
- **Pattern:** Sliding window `atMost(k) - atMost(k-1)`.
- **Hints:** Count subarrays with at most k distinct via two pointers + frequency map: expand right, shrink left while distinct>k, then add `right-left+1`; sum. Answer = atMost(k) - atMost(k-1). k=1 edge works.
- **Reuse / where else:** subarray distinct element constraints, (3/159/340 variants), window counting with duplicates.
- **Rust twist:** `HashMap<i32, i32>` counts, remove key when zero or keep count; helper function taking `&[i32]` and k; `i64` or usize result (fits i32? n=1e4 → n²/10^8 fits i32 but i64 safe).
- **C / Python difference:** C hash map needed; Python dict/Counter; Rust HashMap; same O(n).

### 86. 1044. Longest Duplicate Substring (`p1044_longest_duplicate_substring`)
- **Pattern:** Suffix automaton (or binary search + rolling hash).
- **Hints:** Build a suffix automaton for s; each state tracks max length and number of end positions. Propagate endpos counts in descending length order; the answer is the max length among states with endpos ≥2. Alternatively binary search length and check duplicate substring with hashes (careful collisions).
- **Reuse / where else:** longest repeated substring, substring uniqueness, suffix structures, compression, DNA analysis.
- **Rust twist:** Suffix automaton states have transitions `HashMap<u8, usize>` or fixed arrays; propagate counts by length via counting sort (`Vec<usize>` buckets); length arrays `usize`; bytes for speed; no std suffix array.
- **C / Python difference:** C manual map/array transitions; Python dict automaton or rolling hash; Rust HashMap/Vec states; deterministic SAM avoids hash collisions.

### 87. 1074. Number of Submatrices That Sum to Target (`p1074_number_of_submatrices_that_sum_to_target`)
- **Pattern:** Fix top/bottom row pair, compress columns; count subarrays with sum target using prefix sums + hash map.
- **Hints:** For each top row, maintain `col_sum[j]`; for each bottom row update sums; then count subarrays of `col_sum` summing to target using running prefix and `HashMap<prefix, count>` initialized `{0:1}`. Complexity O(R²·C).
- **Reuse / where else:** 2D subarray sums, max submatrix variants, prefix sum hashing, matrix interval queries.
- **Rust twist:** Use `i64` for sums (matrix values can be negative/multiple); rotate matrix so R≤C to reduce loop dimension if needed; `HashMap<i64, i64>`; avoid `i32` overflow.
- **C / Python difference:** C hash map custom; Python `defaultdict(int)` very concise; Rust HashMap with `entry` or get+insert.

### 88. 1092. Shortest Common Supersequence (`p1092_shortest_common_supersequence`)
- **Pattern:** LCS DP + reconstruction interleaving.
- **Hints:** Compute LCS length DP `dp[i][j]` for suffixes/prefixes. Reconstruct from end: if chars equal, take once; else move in direction of larger dp (prefer consistent tie-break); when one exhausts append remaining. Length = m+n-LCS.
- **Reuse / where else:** shortest common supersequence, diff/merge reconstruction, LCS variants, sequence alignment.
- **Rust twist:** `Vec<Vec<usize>>` or rolling? Reconstruction needs full or parent table; memory (n+1)*(m+1) ~1e6 for 1000 = fine; bytes for ASCII and build `Vec<u8>` then `String::from_utf8`; append slices.
- **C / Python difference:** C 2D rows allocate; Python 2D lists heavy but okay 1000² (maybe memory 16MB+); Rust compact `u16/u32` rows better.

### 89. 1106. Parsing A Boolean Expression (`p1106_parsing_a_boolean_expression`)
- **Pattern:** Stack-based parsing/evaluation.
- **Hints:** Maintain a stack of frames with operator (`!`,`&`,`|`) and collected boolean values; on seen op push frame; on `t`/`f` push value to current frame; on `,` ignore; on `)` pop frame, reduce values (`!`: negate; `&`: all; `|`: any), push result to parent. Final stack value is answer.
- **Reuse / where else:** expression evaluators, AST interpretation with explicit stack, nested function parsing, configuration language parsing.
- **Rust twist:** Define enum/struct frame `{op: char, values: Vec<bool>}`; bytes iterator with `match`; pushing result into stack borrow rules: pop frame first then push to `stack.last_mut()`; stack `Vec`.
- **C / Python difference:** C structs/arrays manual; Python list of tuples easy; Rust enum/struct clear.

### 90. 1125. Smallest Sufficient Team (`p1125_smallest_sufficient_team`)
- **Pattern:** Set cover over bitmasks via DP over covered skills.
- **Hints:** Map required skills to bit positions (≤16). For each person compute skill mask. DP/BFS over masks `0..(1<<m)-1`: for each person, transition `mask | person_mask` with team list `dp[mask] + person` if shorter than existing; return team for full mask. Since state count 2^16 * people 60 might be heavy, iterate states and people with pruning or BFS by team size.
- **Reuse / where else:** minimum set cover, bitmask DP over small universes, team/resource selection, shortest path on subset states.
- **Rust twist:** `u32` masks, `Vec<Vec<usize>>` or `Vec<Option<Vec<usize>>>` states; memory could be huge if storing full Vec per state; store parent+last or BFS by team size; `1usize<<m` size; prune people masks (deduplicate / supersets) optional.
- **C / Python difference:** C arrays/backtracking; Python DP dict or BFS with lists; Rust `Vec<Option<Vec<usize>>>` okay for m≤16? 65k states each small Vec overhead; use parent tracking or BFS Vec<Vec<usize>>; careful memory.

### 91. 1192. Critical Connections in a Network (`p1192_critical_connections_in_a_network`)
- **Pattern:** Tarjan's bridge-finding via DFS low-link values.
- **Hints:** DFS with discovery time `disc[u]` and `low[u]`; for edge `(u,v)` with edge id, skip only the parent edge id (not all parent connections); if `v` unvisited, recurse, update `low[u]`; if `low[v] > disc[u]`, `(u,v)` is a bridge. If `v` visited, `low[u] = min(low[u], disc[v])`. Use iterative DFS/stack for n up to 1e5 to avoid stack overflow.
- **Reuse / where else:** articulation points/bridges, 2-edge-connected components, network reliability, cycle detection.
- **Rust twist:** Adjacency `Vec<Vec<(usize,usize)>>` (neighbor, edge id); iterative DFS with explicit stack of frames `(u, parent_edge_id, next_index)`, or recursive with risk; `Vec<usize>` disc/low/timer; 0-indexed edges. Be careful skipping edge id not parent vertex.
- **C / Python difference:** C recursion/arrays; Python recursion needs `sys.setrecursionlimit` or iterative; Rust recursion can overflow too; iterative stack is robust.

### 92. 1235. Maximum Profit in Job Scheduling (`p1235_maximum_profit_in_job_scheduling`)
- **Pattern:** Weighted interval scheduling: sort by end time + DP with binary search.
- **Hints:** Sort jobs by end time. `dp[i]` = max profit using first i jobs. For job i (1-indexed), find last job `p` whose end ≤ start_i via binary search on sorted ends; `dp[i] = max(dp[i-1], profit_i + dp[p])`. Answer `dp[n]`.
- **Reuse / where else:** weighted interval scheduling, event scheduling with compatibility, DP with binary search on predecessor, resource booking.
- **Rust twist:** Store tuples `(start,end,profit)`, sort by end; `partition_point(|&e| e <= start)` on ends vector; `i64` profits/sums; use `usize` indices; avoid confusion 0/1 indexing.
- **C / Python difference:** C qsort + binary search; Python `bisect_right`; Rust `partition_point` or custom binary search; O(n log n).

### 93. 1368. Minimum Cost to Make at Least One Valid Path in a Grid (`p1368_minimum_cost_to_make_at_least_one_valid_path_in_a_grid`)
- **Pattern:** 0-1 BFS on grid.
- **Hints:** Moving along the cell's arrow direction costs 0; moving any other direction costs 1 (flip arrow). Use a deque: pop front; for neighbors compute cost; if 0 push_front else push_back; maintain dist grid. Return dist at bottom-right.
- **Reuse / where else:** 0-1 BFS weighted graphs with {0,1} edges, deque shortest path, grid direction puzzles, min-cost path with small edge weights.
- **Rust twist:** `VecDeque<(usize,usize)>`, `Vec<Vec<i32>>` dist initialized large; flatten indices; directions arrays; skip stale entries? Since edges 0/1 and relaxation updates, deque may contain duplicates; standard 0-1 BFS works with dist checks; `i32` costs.
- **C / Python difference:** C deque array; Python `collections.deque`; same; Rust VecDeque.

### 94. 1463. Cherry Pickup II (`p1463_cherry_pickup_ii`)
- **Pattern:** Row-by-row DP over two robot column positions.
- **Hints:** Both robots start at row 0 columns 0 and C-1; at each row they move to `c-1,c,c+1` within bounds. DP over `(c1,c2)` stores max cherries; transition 9 combinations from previous row; add `grid[r][c1] + (if c1!=c2 grid[r][c2] else 0)`. Use `-inf` sentinel for unreachable. Answer max of last row.
- **Reuse / where else:** two-agent synchronized grid DP, multi-path collection, robot path planning, DP dimension reduction.
- **Rust twist:** `Vec<Vec<i32>>` 2D dp sized C×C; C≤70; arrays 9 transitions; sentinel `i32::MIN/4` to avoid overflow; reuse row buffers swap.
- **C / Python difference:** C static arrays/loops; Python list comprehension; Rust flat/2D Vec; same O(rows*cols²).

### 95. 1723. Find Minimum Time to Finish All Jobs (`p1723_find_minimum_time_to_finish_all_jobs`)
- **Pattern:** Binary search makespan + backtracking assignment to k workers with pruning.
- **Hints:** Binary search `T` between max job and total sum; feasibility: sort jobs descending, assign each to a worker whose load + job ≤ T, recurse, undo; prune symmetric workers (same load), skip duplicate loads, if a job can't fit anywhere fail; maybe choose best/LPT greedy bounds. Answer smallest feasible T.
- **Reuse / where else:** makespan scheduling, bin packing, load balancing, branch-and-bound with symmetry breaking.
- **Rust twist:** `Vec<u64>`/`Vec<i32>` loads; recursion with sorting `sort_unstable_by(|a,b| b.cmp(a))`; pruning is critical for n≤12–16; use `bool` return and early exit.
- **C / Python difference:** C arrays/recursion; Python recursion+list; both need strong pruning; use i32/i64 for sums.

### 96. 1857. Largest Color Value in a Directed Graph (`p1857_largest_color_value_in_a_directed_graph`)
- **Pattern:** Kahn topological sort + DP of per-color counts.
- **Hints:** Build adjacency and indegree. Process nodes in topological order; `dp[v][color]` = max count of that color along any path ending at v; initialize own color=1; for each outgoing edge `u->v`, propagate `dp[u][c]` (and `+1` if color[v]==c). Update max. If processed < n → cycle → return -1.
- **Reuse / where else:** DAG longest path with labels, cycle detection via Kahn, task dependency analysis, build pipelines.
- **Rust twist:** `Vec<[i32; 26]>` or `Vec<Vec<i32>>`; colors bytes `b - b'a'`; `VecDeque` queue; memory `n*26` okay (n≤1e5 → 10MB); careful no recursion; propagate only positive states.
- **C / Python difference:** C allocate `n*26` ints; Python 2D lists big but fine; Rust `[i32;26]` compact; algorithm O((V+E)*26).

### 97. 2141. Maximum Running Time of N Computers (`p2141_maximum_running_time_of_n_computers`)
- **Pattern:** Binary search answer + feasibility sum of `min(battery, t)`.
- **Hints:** For candidate time `t`, total available energy usable up to t per battery is `sum min(b_i, t)`; feasible iff `sum >= n * t` (each of n computers consumes 1 per unit time, batteries can split? This problem allows plugging/swapping instantly). Binary search smallest t satisfying (upper bound sum/n or max battery). Return max t.
- **Reuse / where else:** resource pool scheduling, feasibility+monotone binary search, divisible resource allocation, capacity planning.
- **Rust twist:** `i64` sums/binary search (sum batteries can exceed i32? n=100, 1e13? Use i64); condition `sum.min(t)`; `mid=(lo+hi+1)/2` upper-bin mid to avoid off-by-one.
- **C / Python difference:** C 64-bit sums needed; Python big ints; Rust i64.

### 98. 2376. Count Special Integers (`p2376_count_special_integers`)
- **Pattern:** Combinatorial digit DP for no-repeated-digit numbers ≤ n.
- **Hints:** Count all special numbers of length `< len(n)` (first digit 1-9, subsequent from remaining 9,8,...). Then scan digits of n left-to-right with a `used` bitmask: at each position count allowed smaller digits (respecting no leading zero at first), add `count * P(remaining digits, remaining positions)`; if current digit already used, stop; at end include n itself. Permutations count via factorials/falling factorial.
- **Reuse / where else:** digit DP/permutation digit counting, constrained numbers, combinatorics, K-th special numbers.
- **Rust twist:** `u16` used mask; precompute factorial/perm counts; `n` bytes/digits; handle len up to 10; result fits i32; careful first digit choices exclude 0; `i64` intermediate.
- **C / Python difference:** C integer digit extraction/loops; Python str(n) easy; Rust `n.to_string().bytes()` or digits vector; permutation math same.

### 99. 2448. Minimum Cost to Make Array Equal (`p2448_minimum_cost_to_make_array_equal`)
- **Pattern:** Weighted median.
- **Hints:** Cost `sum |nums[i]-x| * cost[i]`; minimize by choosing weighted median: sort pairs by value, find first value where cumulative cost reaches `>= total_cost/2` (weights); compute cost with `i64` using that value. Convex piecewise-linear function.
- **Reuse / where else:** weighted median/L1 minimization, facility location on a line, robust statistics, convex optimization over sorted arrays.
- **Rust twist:** Sort `(value,cost)` pairs; `i64` for total cost (values up to 1e6, costs up to 1e6, n 1e5 → 1e17) — must use `i64`; avoid casting f64.
- **C / Python difference:** C requires 64-bit sums; Python ints safe; sorting pairs; same weighted median derivation.

### 100. 2493. Divide Nodes Into the Maximum Number of Groups (`p2493_divide_nodes_into_the_maximum_number_of_groups`)
- **Pattern:** Bipartite check + BFS distances per component (graph diameter/radius).
- **Hints:** The graph must be bipartite; if any component has an odd cycle return -1. Groups correspond to layers by distance from a starting node; for each connected component find max possible groups = max shortest-path distance from some node + 1 (compute BFS from every node in component or use two-sweep? In general graphs not trees; do BFS from every node in component since total n≤500). Sum over components.
- **Reuse / where else:** bipartiteness and graph coloring, layered grouping, graph eccentricity, BFS component analysis.
- **Rust twist:** Adjacency `Vec<Vec<usize>>`; color array `-1` unvisited, BFS queue; component vertex list; BFS from each node tracking max distance; `VecDeque`; O(sum component²) acceptable n≤500.
- **C / Python difference:** C adjacency arrays/queues; Python lists/deque; Rust VecDeque; same.

---

## Cross-language cheat sheet (Rust vs C vs Python)

| Topic | Rust | C | Python |
|---|---|---|---|
| Dynamic arrays | `Vec<T>` (bounds checked; `get_unchecked` unsafe) | `malloc/realloc`, manual length/capacity | `list` / `bytearray` |
| Hash maps/sets | `HashMap`/`HashSet` (randomized hasher, no `BTree*` ordering) | no stdlib; implement/provide uthash etc. | `dict`/`set` built-in |
| Ordered map/set | `BTreeMap`/`BTreeSet` | implement or third-party | no stdlib (needs `sortedcontainers` or bisect lists) |
| Heap | `BinaryHeap<T>` **max-heap**; wrap `Reverse` for min | implement `qsort`-like heap manually | `heapq` **min-heap** (negate for max) |
| Deque | `VecDeque<T>` | ring buffer manual | `collections.deque` |
| Linked lists/trees | ownership: `Option<Box<Node>>` / `Rc<RefCell<Node>>`; index arenas for speed | raw pointers + `malloc/free`; manual memory management | objects + GC references; simple but slower |
| Recursion depth | OS stack (risk for n large); iterative stacks for DFS | stack limited; iterative for large graphs | default recursion limit ~1000; set higher or iterative |
| Integer overflow | debug panics, release wraps (check with `checked_*`/wider types) | signed overflow is UB; use fixed-width types | arbitrary precision ints (no overflow, different perf) |
| String indexing | `&str` UTF-8; use `.bytes()`/`.as_bytes()` for ASCII problems; byte slicing can panic | `char*` byte indexing, manual length/termination | Unicode `str`; indexing by code points, slicing copies |
| Sorting | `sort`, `sort_by`, `sort_unstable_by` (closures) | `qsort` with comparator function | `sorted`/`list.sort(key=...)` |
| Random | no std RNG API for fast local use; `Cell<u64>` xorshift or external crate `rand` | `rand()`/`srand` or custom PRNG | `random` module |
| Priority greedy | `BinaryHeap<Reverse<...>>` | manual heap | `heapq` with negated keys |
| Borrow checker walls | mutable graph/tree traversal, backtracking, DP memo | no borrow checking, aliasing bugs/UB easy | GC removes ownership issues; slower loops |

Practice path: read a problem's hints here → write your own solution in `src/` or a scratch file → run `cargo test` → open the specific deep dive in [`docs/`](docs/README.md) when the pattern is new.
