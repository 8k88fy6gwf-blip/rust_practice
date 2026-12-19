# Walkthroughs 2 — Dynamic Programming & Graphs

---

## 72. Edit Distance

**Intuition → optimal.** Compare prefixes `a[..i]` and `b[..j]`:
`dp[i][j] = min(dp[i-1][j]+1 (delete), dp[i][j-1]+1 (insert), dp[i-1][j-1]+(a[i-1]!=b[j-1]) (replace/match))`. Base: `dp[i][0]=i`, `dp[0][j]=j`. Since each row only needs previous row and current left/diagonal, use one rolling array with `prev_diag` saved before overwrite.

**Correctness.** The last operation on the optimal alignment of prefixes ends with delete, insert, or replace/match; taking the minimum recurrence covers all and optimal substructure holds. Induction on `i+j`.

**Complexity.** `O(mn)` time, `O(min(m,n))` space with rolling rows.

**Rust notes.** Iterate `a.as_bytes()`/`b.as_bytes()` for byte comparisons; keep `prev_diag` before setting `dp[j]`; choose shorter string as rows to minimize memory. `usize` fine (distance ≤ max length).

**Alternatives:** full 2D table for reconstruction; Hirschberg linear space; **Self-check:** empty strings, identical, all replace/insert/delete.

---

## 312. Burst Balloons

**Intuition → optimal.** Forward burst choices alter neighbors; instead choose which balloon is burst **last** in an interval. Pad `nums` with 1 on both sides. Let `dp[l][r]` = max coins from bursting balloons `l..=r` (1-indexed padded). If `i` is last in `[l,r]`, its neighbors at that moment are `l-1` and `r+1`, giving:
`dp[l][r] = max_i dp[l][i-1] + dp[i+1][r] + nums[l-1]*nums[i]*nums[r+1]`.
Evaluate by increasing interval length.

**Correctness.** Last-burst choice decomposes the interval into independent left/right subintervals with fixed boundaries (the last balloon blocks interactions until subintervals are done). Conversely any choice of last i plus optimal subinterval bursts is a valid burst order. Induction on length.

**Complexity.** `O(n³)` time, `O(n²)` space.

**Rust notes.** `Vec<Vec<i64>>` (n≤300, product of three values up to (1e2?) actually nums ≤1e2/ arbitrary; use i64 safe); 1-indexed padded vector simplifies boundaries; iterate `len` from 1..=n, `l`, `r`.

**Self-check:** n=1, all ones, all zeros; compare with brute force for n≤6.

---

## 546. Remove Boxes

**Intuition → optimal.** State needs an extra `k`: `solve(l, r, k)` = max points from boxes `l..=r` plus `k` extra boxes equal to `boxes[r]` attached on the right. Two choices:
1. Remove the trailing group now: `(k+1)² + solve(l, r-1, 0)`.
2. Merge with an earlier same-colored box at `i`: `solve(l, i, k+1) + solve(i+1, r-1, 0)` (keep boxes[r] + k around to combine with boxes[i] later, clear the middle).
Compress consecutive equal boxes to shrink states and avoid redundant branching.

**Correctness.** In an optimal strategy, the group containing the rightmost color either is removed before merging with earlier same-color boxes (case 1) or merges with the rightmost earlier such box `i`, at which point boxes between `i` and `r` are removed independently (case 2). Induction on interval length/k.

**Complexity.** `O(n⁴)` worst-case time, `O(n³)` memo states (compressed n often smaller; n≤100).

**Rust notes.** After run-length compression (store value & count, or adapt k units), memoize with `HashMap<(usize,usize,usize), i32>` or 3D `Vec` if n small; recursion depth ≤n; compute before insert to avoid borrow issues.

**Self-check:** single color, alternating colors, all same, small n vs brute force.

---

## 730. Count Different Palindromic Subsequences

**Intuition → optimal.** Interval DP `dp[i][j]` = number of distinct non-empty palindromic subsequences in `s[i..=j]` mod 1e9+7.
- If `s[i] != s[j]`: `dp[i][j] = dp[i+1][j] + dp[i][j-1] - dp[i+1][j-1]` (inclusion-exclusion).
- If equal, let `lo`/`hi` be first/last occurrence of `s[i]` strictly inside `(i,j)`:
  - no inner occurrence: `2 * dp[i+1][j-1] + 2` (wrap each inner palindrome with both ends + two single-char palindromes `s[i]`, `s[i]s[j]`).
  - exactly one inner occurrence: `2 * dp[i+1][j-1] + 1` (wrapping overlaps `s[i]s[i]` once).
  - ≥2 inner occurrences: `2 * dp[i+1][j-1] - dp[lo+1][hi-1]` (wrapped palindromes whose interior starts/ends at first/last inner char already counted; subtract inner interval).
Modulo with non-negative result.

**Correctness.** Every distinct palindrome in `[i,j]` either doesn't use both endpoints (inclusion-exclusion case) or is formed by wrapping a distinct palindrome in `(i,j)` with `s[i]==s[j]`, plus single-character/duplicate cases handled by inclusion-exclusion on inner occurrences.

**Complexity.** `O(n²)` time/space with precomputed next/prev occurrence arrays (or `O(n³)` if searching).

**Rust notes.** Store `i64` modulo values; subtraction can be negative → use `.rem_euclid(MOD)` or add MOD before `%`. Bytes `b'a'..=b'd'`. For n≤1000, `Vec<Vec<i64>>` ~8MB fine.

**Self-check:** "a", "aa", "aaa", "aba", "abca"; compare small n with brute distinct set.

---

## 741. Cherry Pickup

**Intuition → optimal.** Going forward then back is equivalent to two walkers moving simultaneously from `(0,0)` to `(n-1,n-1)`, both taking `2n-2` steps. At step `t`, each walker's column is determined by its row: `c = t - r`. State `(t, r1, r2)` (or `(r1,r2)` per layer) = max cherries collected by both; if both on same cell count value once. Transition over 4 combinations of previous rows/down-right moves. Unreachable (`-1` cells) invalid; return max(0, answer) since a path always exists trivially (pickups can be 0/positive; LeetCode guarantees start/end 0).

**Correctness.** Any pair of forward/back paths maps to two synchronized forward paths with the same collected multiset of cells (excluding double count), and vice versa. DP enumerates all such pairs with optimal substructure over step layers.

**Complexity.** `O(n³)` time (steps 2n × n² states), `O(n²)` space with rolling layers.

**Rust notes.** Use `Vec<Vec<i32>>` per step or memo `HashMap<(usize,usize,usize), i32>`; sentinel `-1` for unreachable in grid, `i32::MIN/4` for DP values; avoid recursing deep with memo if iterative layer easier. Check bounds for columns.

**Self-check:** 1x1, blocked start/end, sample 3x3.

---

## 1463. Cherry Pickup II

**Intuition → optimal.** Both robots start row 0 at columns `0` and `cols-1`; each row both move to `c-1, c, or c+1`. DP row by row with state `(c1, c2)` = max cherries up to current row. Transition from previous `(p1,p2)` where `|c - p| ≤ 1` (9 combos); collect `grid[r][c1] + (if c1 != c2 { grid[r][c2] } else 0)`.

**Correctness.** State captures all relevant history (only current columns matter for future moves); optimal substructure across rows holds. Unreachable states use `-inf`; cells outside bounds invalid.

**Complexity.** `O(rows * cols²)` time with constant factor 9 and `O(cols²)` space.

**Rust notes.** `Vec<Vec<i32>>` dp with `i32::MIN/4`; nested loops with explicit bounds checks (`c1 as isize + d` or guard `c > 0 && c + 1 < cols`) to avoid `usize` underflow. Rows/cols ≤70.

**Self-check:** rows=1, cols=1/2/3, unreachable moves negative.

---

## 887. Super Egg Drop

**Intuition → optimal.** Naive `dp[k][n]` (eggs × floors) is O(K n²) too slow. Invert dimensions: with `t` moves and `e` eggs, how many floors can we guarantee to resolve? `f(t, e) = f(t-1, e-1) + f(t-1, e) + 1` (test at floor `f(t-1,e-1)+1`; if breaks, solve below with e-1 eggs and t-1 moves; if not, above with e eggs and t-1 moves). Base `f(0,e)=0`, `f(t,0)=0`? With 1 egg, `f(t,1)=t`. Find smallest `t` with `f(t,K) >= n`. Equivalent to `sum_{i=1..e} C(t, i) >= n`.

**Correctness.** `f(t,e)` is exactly maximum floors distinguishable by a strategy with t moves/e eggs; recurrence from first drop partitions floors into below (break) and above (survive). Monotone in t, so binary search/iterate finds minimal.

**Complexity.** `O(K log n)` or `O(K * t)` where t≈log n+...; with iterative rows up to t≤~14 for n=1e4, trivial; binary search t with O(K) evaluation.

**Rust notes.** Use `i64` and clamp sums at `n` to prevent overflow; cap `e` at `K.min(t)`; simple 1D arrays updated per move.

**Self-check:** K=1 → n; n=0 (constraints ≥1); large K ≥ n? not needed; compare small n with classical DP.

---

## 691. Stickers to Spell Word / 1125. Smallest Sufficient Team (bitmask DP family)

**691 Stickers to Spell Word.**
- Map distinct chars of `target` to bit indices (≤15); represent each sticker as counts of target chars (cap at target counts). State mask = positions/characters already covered? LeetCode target has distinct chars? If repeated chars, state must track multiset — use mask over **indices** of `target` (positions covered by this sticker greedily), or use target char bitmask with counts (official constraint target length ≤15 and distinct? Actually target may have repeated chars; canonical solution uses bitmask over target positions/characters with per-sticker letter counts and greedily covers unmatched positions). State mask of matched positions; from mask apply each sticker: for each target position not covered, if sticker has remaining that char, cover it. BFS by number of stickers or DP level.
- **Correctness:** At each state, applying a sticker optimally covers as many remaining target positions as possible (no benefit to withholding a char since all chars in sticker are free/useful only forward). BFS explores minimal stickers per mask; first full mask level = answer.
- **Complexity:** `O(2^m * stickers * m)` worst; m = target length ≤15 (bitmask 32768).
- **Rust twist:** `usize` mask, `[u8;26]` sticker counts, `Vec<i32>` distances/`VecDeque`; prune stickers with zero coverage; avoid applying sticker that adds no new bit. See hints for 1125 set-cover variant (`Vec<Option<Vec<usize>>>` vs level BFS storing ancestor masks).

**1125 Smallest Sufficient Team.**
- Map required skills to bits (≤16). Each person has skill mask. BFS/DP over `mask`: for every person, `new = mask | person_mask`; if shorter team, record predecessor (stage/mask) for reconstruction; answer for full mask. Level-by-level BFS automatically yields minimum team size; store `parent_mask`/`parent_person` arrays to reconstruct.
- **Correctness:** States are covered-skill sets; transitions add one person; BFS shortest path gives min team; every team maps to a path. Prune people whose mask adds nothing or dominated masks for speed.
- **Complexity:** `O(people * 2^m)` time, `O(2^m)` memory (m≤16).

**Cross-check:** both are subset-state shortest path problems; use `Vec` indexed by mask rather than `HashMap`; iteration by BFS layer avoids storing Vec<usize> per state for 1125.

---

## 329. Longest Increasing Path in a Matrix

**Intuition → optimal.** Orient each cell to larger-valued neighbors → DAG. Longest path in DAG: either (a) memoized DFS returning `1 + max(dfs(larger neighbor))`, or (b) Kahn peeling: outdegree per cell, queue nodes with outdegree 0 (no larger neighbors: these have path length 1), process layers; number of layers = longest increasing path, decrement neighbor outdegrees when popping.

**Correctness.** Strictly increasing edges cannot cycle, so DAG DP valid; each cell's longest path = 1 + best neighbor; layering counts longest chain.

**Complexity.** `O(rows*cols)` time/space.

**Rust notes.** Iterative Kahn avoids recursion depth and memo borrow friction: flatten indices, `Vec<u32>` outdegree, `VecDeque<usize>`; check bounds with row/col arithmetic or padded grid. Memo DFS alternative uses `Vec<Vec<i32>>` and copies values before recursive calls.

**Self-check:** all equal (answer 1), strictly decreasing/increasing, 1×n grid.

---

## 1857. Largest Color Value in a Directed Graph

**Intuition → optimal.** Kahn topological sort. Maintain `dp[v][c]` = max number of nodes with color c on any path ending at v. Initialize `dp[v][color(v)] = 1`. Pop zero-indegree nodes; for each edge `v→u`, propagate `dp[u][c] = max(dp[u][c], dp[v][c] + (color(u)==c))`; update global max. If processed count < n, graph has cycle → return -1.

**Correctness.** In topological order all predecessors of v processed before v, so DP captures optimal path color counts; any path's color-c count is built incrementally. Kahn processed count detects cycles exactly.

**Complexity.** `O((V+E) * 26)` time, `O(26V)` space.

**Rust notes.** `colors.as_bytes()[v] - b'a'`; `Vec<[i32; 26]>` ~10 MB for V=1e5; `VecDeque<usize>` queue; note self-loops/parallel edges handled by indegree counting correctly.

**Self-check:** single node, cycle → -1, multiple paths with colors.

---

## 1192. Critical Connections in a Network

**Intuition → optimal.** An edge is a bridge iff it is not part of any cycle. Tarjan DFS: `disc[u]` discovery time, `low[u]` = minimum discovery time reachable from subtree of u via at most one back edge (including u). For tree edge `(u,v)`: after DFS of v, `low[u] = min(low[u], low[v])`; if `low[v] > disc[u]`, `(u,v)` is a bridge. For visited neighbor `v` (not parent edge), `low[u] = min(low[u], disc[v])`. **Skip parent by edge id**, not parent vertex, to handle parallel edges correctly.

**Correctness.** If subtree of v has no back edge to u or ancestors (`low[v] > disc[u]`), removing `(u,v)` disconnects; otherwise a cycle covers it. Low-link invariant maintained by DFS.

**Complexity.** `O(V+E)` time/space.

**Rust notes.** Recursion depth can be 1e5 → use iterative DFS stack of frames tracking parent edge id and adjacency index; adjacency `Vec<Vec<(usize, usize)>>` storing (neighbor, edge_id); edge list → adjacency with unique ids. See actual solution `src/p1192_*.rs`.

**Self-check:** tree (all edges bridges), triangle (no bridges), parallel edges (not bridges), disconnected allowed? (constraints connected but handle roots).

---

## 913. Cat and Mouse

**Intuition → optimal.** Finite game graph states `(mouse, cat, turn)` where turn 0 = mouse moves, 1 = cat moves. Terminal: mouse at node 0 → mouse wins (label 1); mouse == cat → cat wins (label 2). Other states may cycle → draw (0). **Retrograde BFS:**
1. Compute outdegree for each non-terminal state (mouse: degree(mouse), cat: degree(cat) excluding mouse's node? cat cannot move onto mouse because mouse==cat is terminal—cat's moves only to graph neighbors; moving onto mouse immediately gives cat win? In game, cat moves to mouse node → state mouse==cat terminal already; outdegree includes those moves as winning terminal states? Standard solutions count degrees of cat neighbors and handle terminal states).
2. Initialize queue with all terminal states (label 1 or 2) and enqueue them.
3. Pop state `s`; for each predecessor `p` (reverse edges): if `p` unresolved:
   - if the player to move at `p` can move to a state that makes them win (i.e., successor is losing for the other player: mouse-turn state moving to mouse-win, or cat-turn state moving to cat-win), then `p` gets winning label;
   - else decrement `p`'s remaining moves; if remaining == 0, all moves from `p` give opponent win → label losing for mover (i.e., winner is opponent).
4. Unresolved after BFS = draw (0). Answer is outcome of state `(1, 2, 0)` (mouse=1, cat=2, mouse's turn).

**Correctness.** Attractor computation of reachability games: least fixed point of winning/losing propagation; remaining states admit infinite play avoiding losing → draw.

**Complexity.** `O(V * (V + E))`? States `2 * V²` (V≤50), transitions up to `2*V²*degree`; O(V³) worst, fine. Memory O(V²).

**Rust notes.** Encode state as `((mouse*V + cat)<<1) | turn`, flat arrays `outcome: Vec<i8>` (-1 unknown, 0 draw, 1 mouse, 2 cat), `degree`. Build reverse transitions/predecessors on the fly: for mouse turn state, predecessors are same (m,c) with cat's turn; previous mouse positions are neighbors of m in original graph; for cat turn, predecessors have mouse's turn with previous cat positions neighbors of c. Simpler: precompute for each node outgoing neighbors; generate predecessors from neighbors list. Tests small graph from problem.

**Self-check:** sample graph (answer 1/2/0?), graph where cat can catch eventually, draw cycle.
