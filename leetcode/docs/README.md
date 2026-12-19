# Deep Dives — Theory & Rust Twists

These notes accompany [../HINTS.md](../HINTS.md) and the 100 solutions in [`../src/`](../src/). Each deep dive takes a recurring concept family, develops the **theory** (invariants, correctness sketch, complexity, common failure modes), then connects it to **the Rust-specific twist** and the **C/Python contrast**, using the problems in this crate as examples.

| Deep dive | Theory covered | Representative problems |
|---|---|---|
| [Dynamic Programming](dynamic_programming.md) | optimal substructure, state design, interval / bitmask / digit / state-machine / path DP, top-down vs bottom-up, memory tricks | Edit Distance, Burst Balloons, Remove Boxes, Strange Printer, Student Attendance II, Stickers, Cherry Pickup, Super Egg Drop |
| [Graphs & Search](graphs_and_search.md) | BFS/DFS, DAG topology, Dijkstra/minimax, 0-1 BFS, DSU, bridges, Euler trails, bipartiteness, retrograde games, implicit graphs | Word Ladder, Swim in Rising Water, Redundant Connection II, Bricks Falling, Critical Connections, Reconstruct Itinerary, Cat and Mouse |
| [Search, Two Pointers & Monotonic Structures](search_two_pointers_monotonic.md) | monotonic stack/deque invariants, sliding window, partition/answer binary search, prefix sums, Fenwick, merge-count, pigeonhole buckets | Median of Two Arrays, Largest Rectangle, Sliding Window Max, Split Array Largest Sum, K-th Pair Distance, Count Smaller, Reverse Pairs, Maximum Gap |
| [Data Structures & Design](data_structures_and_design.md) | two heaps, ordered maps, interval maps, frequency buckets, randomized O(1) collections, amortized analysis, arena linked lists | Median from Stream, Sliding Window Median, Range Module, My Calendar III, LRU/LFU style, All O`one, Insert/Delete/GetRandom, K-th Lexicographical |
| [Strings, Tries & Automata](strings_tries_automata.md) | trie invariants, BFS on strings, suffix automaton endpos counts, palindrome DP, parser stacks, serialization, lexicographic prefix trees | Word Search II, Word Ladder II, Palindrome Pairs, Longest Duplicate Substring, Basic Calculator, Number of Atoms, Parse Boolean, Concatenated Words |
| [Bitmask, Digit DP & Number Theory](bitmask_digit_math.md) | subset-state graphs, bit operations, digit combinatorics, modular arithmetic, overflow bounds, gcd/slope normalization | Stickers, Smallest Sufficient Team, Shortest Superstring, Sudoku, N-Queens, Number of Digit One, Non-consecutive Ones, Count Special Integers |
| [Geometry, Sweep Line & Order Statistics](geometry_sweep_orders.md) | cross product/orientation, convex hull with collinear points, sweep events + multiset, coordinate compression, weighted median | Erect the Fence, Max Points on a Line, Skyline Problem, Maximum Gap, Minimum Cost to Equalize Array |
| [Backtracking, Greedy & Games](backtracking_greedy_games.md) | search-space framing, pruning, symmetry breaking, duplicate elimination, exchange arguments, retrograde game solving | Sudoku Solver, N-Queens, Remove Invalid Parentheses, Expression Add Operators, 24 Game, Candy, Refueling Stops, Cat and Mouse, Minimum Time Finish Jobs |
| [Rust Patterns for Hard LeetCode](rust_patterns.md) | ownership-friendly linked/tree/graph representations, `Option<Box>`, `Rc<RefCell>`, arena indices, heaps/ordered maps/deques, integer casts, bytes vs chars, memoization/backtracking with borrows | nearly all Rust-specific walls in the crate |

## Suggested study loop

1. Read the problem + [`HINTS.md`](../HINTS.md) entries; attempt your own solution.
2. Run `cargo test` and compare with `../src/pNNNN_*.rs`.
3. Read the matching deep dive section for the concept; re-derive why the invariant holds.
4. Write the same solution mentally in C or Python: what changes (memory model, collections, overflow)?
5. Do the exercises at the bottom of each deep dive.
