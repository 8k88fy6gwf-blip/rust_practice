# Graphs, Grids & Search — Theory & Rust Twists

Many "hard" problems are shortest-path, reachability, ordering, or connectivity problems hiding inside grids, strings, or game rules. The core skill is **choosing the right graph** (vertices/edges/implicit state) and the right traversal.

## 1. Graph representations

- **Adjacency list:** `Vec<Vec<usize>>` or `Vec<Vec<(usize, weight)>>`; O(V+E) memory and traversal.
- **Edge list:** useful for DSU/Kruskal/bridges where edge ids matter (`(u,v,id)`).
- **Implicit graph:** neighbors generated on the fly from grid coordinates, word mutations, or states `(row,col,mask)` — no adjacency storage needed.
- **State-space graph:** when history matters (keys, jumps, eggs), include the history in the vertex (bitmask, jump length, turn).

```text
Graph algorithm selection
──────────────────────────────────────────────────────────────
unweighted shortest path?             → BFS
weights 0/1?                          → 0-1 BFS (deque)
non-negative weights?                 → Dijkstra (BinaryHeap)
minimize maximum edge along path?     → minimax Dijkstra (max instead of +)
DAG ordering/cycle detection?         → Kahn topological sort / DFS colors
connectivity under edge deletions?    → reverse-time DSU
static connectivity/cycles undirected?→ DSU path compression + union by size
bridges/articulation points?          → Tarjan low-link
Euler trail (use every edge once)?    → Hierholzer
bipartite / odd cycle?                → 2-coloring BFS
2-player win/loss with loops?         → retrograde BFS on game graph
```

## 2. BFS and DFS

- **BFS** explores by distance in unweighted graphs. Mark visited when enqueued (not when popped) to avoid duplicate entries.
- **DFS** suits reachability, components, topological order, backtracking, bridge/low-link, tree DP. Recursive DFS can overflow the stack on n≈1e5 paths (critical for 1192); use an explicit stack for large graphs.
- **Multi-source BFS:** push all sources at distance 0 — used for boundary flood (407) and bus routes (815).
- **BFS on implicit states:** 127/126 Word Ladder (mutate one character), 864 Keys and Doors (`(r,c,key_mask)`), 854 K-Similar Strings (swap at first mismatch), 818 Race Car (`(pos,speed)` with pruning), 691 Stickers (mask states).

## 3. Topological sort and DAG DP

- **Kahn's algorithm:** compute indegrees, queue zeros, process, decrement neighbors; if processed < V, a cycle exists.
- **329 Longest Increasing Path:** orient edges from smaller to larger values; peel layers by outdegree and count layers (or DFS+memo).
- **1857 Largest Color Value:** Kahn + `dp[u][color]` propagated along edges; if processed < n return -1 (cycle).
- **332 Reconstruct Itinerary:** Eulerian trail via Hierholzer: DFS consuming smallest edge, append nodes postorder, reverse. With lexicographic order, sort adjacency descending and pop from back.

## 4. Weighted shortest paths & variants

- **Dijkstra** with binary heap: `O((V+E) log V)` for non-negative weights.
- **Minimax Dijkstra** (bottleneck path):
  - **778 Swim in Rising Water:** cost of a path = maximum cell value; relax `new_cost = max(cost, grid[nr][nc])`; min-heap by cost; first pop of target gives answer.
  - **407 Trapping Rain Water II:** boundary flood; water level is max boundary height along the path.
- **0-1 BFS:** weights 0 or 1 use a deque: cost-0 edges push_front, cost-1 push_back; each vertex popped at most twice-ish, O(V+E). Example: **1368** grid directions (flip cost 0/1).

## 5. Disjoint Set Union (DSU / Union-Find)

- Operations: `find(x)` with path compression, `union(a,b)` by rank/size → inverse-Ackermann amortized.
- **685 Redundant Connection II:** directed tree + one extra edge; find node with indegree 2; try removing each candidate edge and validate via DSU cycle check; if no indegree-2, the edge closing the undirected cycle is redundant.
- **803 Bricks Falling When Hit:** process hits in reverse. Mark removed bricks first; build DSU on surviving bricks connected to virtual roof; restore hit bricks in reverse and measure newly connected count. Offline deletion = reverse insertion.
- **765 Couples Holding Hands:** greedy swaps with position map; also expressible via DSU over couple pairs.
- **827 Making A Large Island / 2493:** component labeling/coloring and DSU/flood fill.
- **827** labels components first (BFS/DFS) and for each 0 sums distinct neighbor component sizes.

## 6. Bridges & low-link (Tarjan)

- **1192 Critical Connections:** DFS discovery time `disc[u]` and `low[u]` (min discovery reachable using at most one back edge); tree edge `(u,v)` is a bridge iff `low[v] > disc[u]`. Skip parent **edge id**, not parent vertex, to handle multiedges correctly. Iterative DFS avoids recursion limits.
- Same machinery generalizes to articulation points and biconnected components.

## 7. Grid & flood-fill patterns

- Keep a `visited` grid or reuse the input with a sentinel value.
- Flatten `(r,c)` to `id = r*cols + c` for DSU/arrays and decode via `/` and `%` (Rust `usize` default; avoid negative indices by bounds checks with `if nr >= 0` on `isize` or use padded border).
- **803 Bricks Falling**, **407 Rain Water II**, **827 Making Large Island**, **864 Keys and Doors**, **1368 0-1 BFS**, **778 Swim**.
- **827 / 765 / 2493** show the component-labeling template: BFS from each unvisited node, assign component id/size, answer queries via neighbor component IDs.

## 8. Bipartiteness & game graphs

- **2493 Divide Nodes:** graph must be bipartite (2-coloring catches odd cycles); components; groups = layers from a root; maximum groups per component = eccentricity/radius-style BFS max distance + 1, summed over components.
- **913 Cat and Mouse:** finite-state 2-player game with draws. Retrograde analysis:
  - Terminal states: mouse at 0 → mouse win; mouse position == cat position → cat win.
  - Compute outdegree per state; push terminal states into queue.
  - Propagate backwards: if a predecessor can move to a state losing for the opponent, it is winning; when all moves of a state lead to opponent wins, it is losing. Unresolved states are draws.
- The same "retrograde BFS" solves win/lose/draw games on finite directed graphs (checkers endgames, reachability games).

## 9. Implicit graph pitfalls

- **Neighbor generation cost:** word ladder wildcard buckets vs 26-char mutations; avoid O(L×26) string clones where possible (mutate byte vector in place).
- **Visited state identity:** include every piece of history that affects future moves (keys, jumps, speed, turn). Forget one → wrong shortest paths.
- **Pruning infinite state spaces:** race car `(pos,speed)` needs safe bounds (e.g., don't explore positions far beyond target with huge speed); keep pruning proven safe.
- **Edge weights vs transform order:** 0-1 BFS and Dijkstra require non-negative/monotone relaxation; minimax uses `max` not `+`.

## Rust twists

- **`VecDeque`** for BFS/0-1 BFS; push/pop front/back O(1).
- **`BinaryHeap<Reverse<...>>`** for min-heap Dijkstra/minimax. `BinaryHeap` is max-heap; wrap keys in `std::cmp::Reverse` or implement custom `Ord`. Tuples `(cost, node)` derive lexicographic `Ord`.
- **Borrowing adjacency during BFS:** iterate `for &v in &adj[u]`, mutate dist/queue; keep `u` owned; if needing to modify graph during traversal, use indices/remove or collect neighbors first.
- **Iterative DFS:** stack of `(u, parent_edge, next_idx)` or explicit frame enum; recursive DFS can overflow on chain graphs (1192) — the repo's solution uses iterative Tarjan for this reason.
- **DSU struct:**
  ```rust
  struct Dsu { parent: Vec<usize>, size: Vec<usize> }
  impl Dsu {
      fn find(&mut self, x: usize) -> usize { if self.parent[x] != x { self.parent[x] = self.find(self.parent[x]); } self.parent[x] }
      fn union(&mut self, a: usize, b: usize) -> bool { ... }
  }
  ```
  Recursion depth of `find` is tiny after path compression; use iterative if worried.
- **Grids:** `Vec<Vec<u8>>`/`Vec<Vec<i32>>`; bounds check before indexing; flatten for DSU (usize ids) to avoid 2D hash keys. Tuple `(usize,usize)` as `HashSet` key works (Hash + Eq derived).
- **String graph nodes:** `HashMap<String, usize>` maps to dense indices; intern words to avoid cloning strings in queues (`VecDeque<usize>` + `Vec<String>` table).
- **Bitmask states:** `(usize,usize,u8)` tuples or pack `((r*cols + c) << 6) | mask` into `usize` for compact `HashSet`/array visited.
- **Game retrograde queue:** use `VecDeque`; reverse edges can be generated by scanning neighbors (since graph is undirected/known transitions), no need to store reverse adjacency explicitly when degrees are small.
- **Memory:** visited arrays of `bool`/`u8` are compact and faster than `HashSet<usize>` for dense grids; use `Vec<u8>` with index arithmetic.

## C / Python contrasts

- **C:** no std hash sets/maps or heap — implement DSU/Dijkstra/BFS with arrays and custom hash table if needed. Manual bounds checks and `int` casts for grid neighbors; recursion risk; `malloc` adjacency lists. Fast but verbose and error-prone.
- **Python:** `collections.deque`, `heapq`, dict/set make graph code short; recursion default limit ~1000 requires `sys.setrecursionlimit` or iterative DFS; tuple keys convenient; loops slower, so choosing O(V+E) algorithms matters more. `heapq` is min-heap; no `Reverse` wrapper needed.
- **Rust:** strong fit for explicit adjacency vectors, arenas, and compact state arrays; main hurdles are tree/list ownership (`Rc<RefCell>`), borrow checker when mutating while iterating, and enums for search frames. Iterative algorithms sidestep both recursion and borrow issues.

## Checklist

- Did you choose the graph/state representation before coding?
- Are visited states marked at the right time (enqueue vs pop) and do they include all history?
- Are cycles handled (Kahn processed count, DFS colors/edge ids, DSU)?
- Are edge weights/orderings appropriate for BFS vs Dijkstra vs 0-1 BFS vs minimax?
- Could recursion overflow? Convert to iterative if depth can be O(n).
- Are grid/neighbor indices checked without integer underflow?
- Are reverse-time/deletion/offline tricks applicable (DSU)?
- Output ordering requirements (e.g., lexical path 332) handled by sorting direction?

## Exercises

1. Implement 1192 with recursive Tarjan and compare correctness/stack behavior to the iterative version on a chain of length 1e5.
2. Modify 778 Swim in Rising Water to also return the path; compare storing parents vs re-running BFS on ≤T threshold.
3. Explain why 0-1 BFS can push a vertex multiple times and why the algorithm stays linear in V+E (or O(E)).
4. Design DSU for 803 Bricks Falling with hit positions appearing multiple times in `hits`; what should the reverse-time answer be for duplicates?
5. In 913 Cat and Mouse, prove the retrograde propagation preserves correct win/loss/draw classification.
