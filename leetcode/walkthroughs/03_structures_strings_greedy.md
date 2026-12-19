# Walkthroughs 3 — Design, Strings, Backtracking & Greedy

---

## 460. LFU Cache

**Intuition → optimal.** Need O(1) `get`/`put`, eviction of least frequently used with LRU tie-break. Maintain:
- `key → node_index` map; each node stores `(key, value, freq)`.
- `freq → bucket` map, where each bucket is a doubly linked list of nodes in LRU order (head = most recent, tail = least recent evicted first).
- `min_freq` = smallest non-empty frequency (updated on insert when new key freq=1; on evict/remove if bucket empty, increment min_freq).

Operations:
- `get(k)`: if missing return -1; unlink node from bucket[f], push front to bucket[f+1], update min_freq if old bucket emptied and min_freq==f; return value.
- `put(k,v)`: if capacity 0 return; if exists update value and treat as get (increase freq); else evict tail of bucket[min_freq] if size==capacity (remove key map, decrement bucket; if bucket empty and was min, min_freq++), then insert new node at freq 1 and min_freq=1.

**Correctness.** Buckets hold nodes with exact frequency; LRU order within bucket maintained by move-to-front; eviction always chooses min frequency and within it least recently used because `min_freq` tracks lowest non-empty frequency and tail is oldest.

**Complexity.** O(1) per operation (expected for hash maps).

**Rust notes.** Avoid `Rc<RefCell<Node>>` linked graphs: use arena `Vec<Node>` with index links (`prev: Option<usize>`, `next: Option<usize>`), `HashMap<i32, usize>` and `HashMap<u32, Bucket { head, tail, len }>`; free-list optional (reuse removed indices) or `Vec` grow; careful updating `prev/next` for head/tail insertion/removal; `remove` from map when evicted. See `src/p0460_lfu_cache.rs`.

**Self-check:** capacity 0/1, updates to existing key, ties in frequency (LRU), capacity full eviction, get after evict.

---

## 381. Insert Delete GetRandom O(1) — Duplicates Allowed

**Intuition → optimal.** Keep a dense `Vec<i32>` of values for O(1) random sampling by index, and `HashMap<i32, HashSet<usize>>` mapping value → positions in array. Insert: push value, record index. Remove: get any index of value, swap it with the last element of array, pop, update positions: remove old index from value's set, and for the moved last element update its index (remove `last_idx` from its set, insert target index) — handle when target index is the last index itself and when values equal carefully. `get_random`: pick a random index in `0..vals.len()` using a PRNG stored in `Cell<u64>` (because `&self`).

**Correctness.** Dense array contains every inserted occurrence exactly once; index sets match positions; swap-remove preserves O(1) deletion; uniform random index gives uniform random element over multiset (not uniform over distinct values, per problem requirement? Problem: `getRandom` returns a random element with equal probability among its occurrences; uniform array index exactly does that).

**Complexity.** Expected O(1) per operation (HashSet/HashMap average); O(n) space.

**Rust notes.** `Cell<u64>` xorshift: `x ^= x<<13; x ^= x>>7; x ^= x<<17;` then `(x % len as u64) as usize`. Hash iteration order doesn't matter; be careful borrow `positions.get_mut`.

**Self-check:** duplicate inserts, removing one of duplicates, remove last element, empty collection, many duplicates.

---

## 297. Serialize and Deserialize Binary Tree

**Intuition → optimal.** Preorder traversal with a null marker (`#`) uniquely identifies a binary tree: values in preorder with markers for empty children. Serialize recursively/stack: append value or `#`, comma-separated. Deserialize: split tokens, recursive builder consumes next token; `#` returns `None`; else creates node and recursively builds left then right.

**Correctness.** Preorder with null markers is a bijection between binary trees and token sequences: root first, then left subtree tokens, then right subtree tokens; base `#` for empty. Induction on tree size proves round-trip.

**Complexity.** O(n) tokens/time/space.

**Rust notes.** LeetCode uses `Option<Rc<RefCell<TreeNode>>>`: replacement for `Option<Box<TreeNode>>`. For `Rc<RefCell>`: clone child handles out of borrow before recursion, or use iterative stack with `Rc`; avoid holding `Ref` across recursive calls or `borrow_mut` for construction. For deserializer, create `Rc::new(RefCell::new(TreeNode{..}))` and set children while building. Use an index into `tokens: Vec<&str>` to consume sequentially; parse ints via `.parse::<i32>()`.

**Self-check:** empty tree, left-only chain, right-only chain, single node, negative values, duplicate values.

---

## 212. Word Search II

**Intuition → optimal.** Build a trie of `words` (terminal stores word index to collect once). DFS from every board cell: at `(r,c)`, follow trie edge matching `board[r][c]`; if terminal, record word; mark visited by temporarily replacing board char with a sentinel, recurse 4 neighbors, restore. Prune trie nodes/remove word at terminal after found so repeated searches skip it.

**Correctness.** Every path in grid spelling a dictionary word corresponds to a trie walk from some start cell; DFS explores all simple paths (visited restore ensures each cell once per path). Recording at terminal collects exactly words present; dedupe by clearing terminal word.

**Complexity.** `O(R*C*4^L)` worst-case for long paths, bounded by trie branching; typical fast; memory O(total dictionary chars + R*C).

**Rust notes.** Arena trie `Vec<TrieNode>` with `children: HashMap<u8, usize>` or `[i32; 26]` (lowercase ASCII); return child index before mutating so borrowck is happy. Board as `Vec<Vec<u8>>`; modify/restore byte in place. Use a word list + terminal index to dedupe.

**Self-check:** single cell matches word, overlapping words, duplicate words, no words found, word reuse across different paths.

---

## 1044. Longest Duplicate Substring

**Intuition → optimal.** A **suffix automaton** represents all substrings in O(n) states/edges. For each state, maintain `len` (longest string), `link` (suffix link), `occ` (number of end positions). Build incrementally over bytes:
- New state `cur` with `len = last.len+1`, `occ=1`.
- Follow suffix links while transition `c` missing, set to cur.
- If reach `p` with transition to `q`: if `p.len+1 == q.len` link cur=q; else clone `q` with `len=p.len+1, occ=0`, copy transitions/link, redirect transitions along links, set links of q and cur to clone.
After building, propagate `occ` up suffix links in descending `len` order (counting sort/bucket by length): `occ[link[v]] += occ[v]`. Answer = max `len[v]` among states with `occ[v] >= 2`.

**Correctness.** Each state represents an endpos-equivalence class of substrings; endpos size equals occurrences (with clones initially 0). Propagating along suffix links accumulates end positions; a state with occ≥2 corresponds to a substring appearing at least twice, and its `len` is maximum length in class; max over such states is longest repeated substring.

**Complexity.** O(n) states/transitions/time expected (HashMap transitions; assignment over bytes), O(n) memory.

**Rust notes.** `Vec<State>` with `HashMap<u8, usize>` transitions; clone state carefully; counting sort by `len` uses `Vec<usize>` counts (max len ≤ n). Avoid recursion. Alternative: binary search length + rolling hash with `HashSet<u64>`; collision risk requires verification/double hash.

**Self-check:** all same char, no repeated char (answer ""), repeated patterns overlapping, n small vs brute force.

---

## 224. Basic Calculator

**Intuition → optimal.** Single left-to-right scan with stack for enclosing parentheses. Maintain `result` (value of completed terms in current expression), `sign` (+1/-1), `num` (current number).
- Digit: `num = num*10 + digit`.
- `+`/`-`: fold current `result += sign*num`; reset num; set sign.
- `(`: push `(result, sign)`; reset result=0, sign=1.
- `)`: fold `result += sign*num`; pop `(prev_result, prev_sign)`; `result = prev_result + prev_sign*result`; reset num=0, sign=1.
- End: fold final `num`.
No multiplication/division; unary minus handled because sign flips after operator even when no preceding number (e.g., `-(...)` or `(-...)`).

**Correctness.** Stack frames represent paused outer contexts; finishing a parenthesis computes inner value and combines with outer pending sign; invariant: `result` = sum of completed terms in current context, `sign*num` = pending term.

**Complexity.** O(n) time, O(depth) stack.

**Rust notes.** Iterate `s.as_bytes()`; `i64` arithmetic; treat spaces skip; handle last term after loop. Use `Vec<(i64,i64)>`; ensure `result` update when `')'` with pending number (unary/parenthesized).

**Self-check:** `"1 + 1"`, `"2-1 + 2"`, `"(1+(4+5+2)-3)+(6+8)"`, leading/trailing spaces, nested parentheses.

---

## 301. Remove Invalid Parentheses

**Intuition → optimal.** First scan to count unmatched `)` and leftover `(` → `remove_open` and `remove_close` minimum removals. DFS left-to-right with state `(index, open_balance, removals_left_open, removals_left_close)`:
- At char `(`, either keep (balance+1) or remove if removals_left_open>0.
- At char `)`: if balance>0 keep; remove if removals_left_close>0; if balance==0 cannot keep (must remove).
- Other chars kept.
- Skip duplicate removal branches: at a given DFS level, don't remove the same char twice consecutively (e.g., when removing, skip if previous char identical and previous decision was removal), or collect results into `HashSet<String>` to dedupe.
When index==len and balance==0 and removals==0, add built string to result. Validate final min-removal strings with balance scan optionally.

**Correctness.** The initial scan gives minimum removals needed; DFS enumerates all ways to remove exactly those counts never making balance negative; any valid string with minimum removals corresponds to one such choice path; dedupe by string yields unique answers.

**Complexity.** Worst-case exponential in piles of duplicates; bounded by number of candidate removal sets; LeetCode constraints small-ish.

**Rust notes.** `Vec<u8>`/String buffer mutation; `HashSet<String>` for results; recursion with index; avoid duplicate branches by checking adjacent same parentheses when choosing removal; careful `usize` counts (use `i32` for remove counts).

**Self-check:** `")("`, `"((("`, `"a)b(c)d"`, `"()())()"`, empty/letters.

---

## 135. Candy

**Intuition → optimal.** Constraints: each child ≥1 candy; if rating higher than neighbor then strictly more. Left-to-right pass: start all 1; if `ratings[i] > ratings[i-1]` then `candies[i] = candies[i-1]+1` (ensures left constraint minimal). Right-to-left pass: if `ratings[i] > ratings[i+1]` then `candies[i] = max(candies[i], candies[i+1]+1)` (satisfies right constraint without decreasing already-minimal left allocations).

**Correctness.** Left pass computes minimum needed for increasing runs from left; right pass fixes decreasing runs; any valid assignment must dominate the left/right constraints; two passes yield componentwise minimal sum. Exchange/greedy proof: constraint graph is a path DAG; satisfying each edge minimally with max propagation gives optimum.

**Complexity.** O(n) time, O(n) space (can reduce to O(1)? need array for two passes; O(n)).

**Rust notes.** Use `Vec<i32>` candies; `i64` sum for n large (n*max candies could exceed i32? n=2e4 candies up to 2e4 → sum 4e8 fits i32 but i64 safer). Compare ratings carefully; indices `usize`.

**Self-check:** increasing, decreasing, equal ratings, single child, [1,0,2].

---

## 871. Minimum Number of Refueling Stops

**Intuition → optimal.** Drive from start; maintain max-heap of fuels of all stations reachable with current `startFuel + fuel`. While destination not reachable: if heap empty return -1; pop largest fuel, add to fuel, increment stops (using the best reachable station retroactively — equivalent to deciding to refuel there when passing). Add stations to heap in position order as they become reachable (`station.pos <= startFuel + fuel`).

**Correctness (exchange argument).** Among stations reachable given current fuel, choosing the one with maximum fuel maximizes future reach for the same one stop; replacing any smaller choice with the max only helps. When destination not reachable, no strategy using current stops can proceed without another refuel; greedy picks the strictly best one. If heap empty with unreachable destination, no reachable station remains → impossible.

**Complexity.** O(n log n) time, O(n) heap.

**Rust notes.** Sort stations by position; `BinaryHeap<i32>` max-heap; `i64` for position/fuel sums to avoid overflow; loop index over stations; check target==start or 0 fuel edge.

**Self-check:** target 0, no stations needed, impossible, multiple stations same position, station at/beyond target (ignore harmless).

---

## 1723. Find Minimum Time to Finish All Jobs

**Intuition → optimal.** Minimize makespan (max worker load). Binary search `T` in `[max(job), sum(jobs)]`; feasibility: can we assign jobs to `k` workers each load ≤ T? Sort jobs descending (large first improves pruning) and backtrack: place current job into a worker whose load+job ≤ T; after unsuccessful attempts restore; skip workers with identical current load (symmetry); optionally greedy lower bound / early stop. Feasibility monotone in T; return smallest feasible T.

**Correctness.** Binary search returns minimal T where a valid assignment exists (feasible predicate monotone because larger T permits all assignments of smaller T). DFS explores all assignments up to worker symmetry (identical loads make assignments equivalent for future feasibility), so it returns true iff a valid partition exists. Sorting descending does not reduce the search space's correctness, only order.

**Complexity.** Worst-case exponential backtracking (`O(k^n)`), strong pruning needed; n ≤ 12–16 in constraints, binary search ~log(sum) calls.

**Rust notes.** `loads: Vec<i64>`/`u64`; recursive function with `&[i64]` jobs and `&mut Vec<i64>` loads; track current `job` index; prune if all equal loads; sort jobs via `sort_unstable_by(|a,b| b.cmp(a))`; careful `usize` arithmetic; sum fits i64.

**Self-check:** k=1, k=n, identical jobs, 0 jobs? (constraints ≥1), sample.

---

## 2493. Divide Nodes Into the Maximum Number of Groups

**Intuition → optimal.** Groups are defined by edges connecting consecutive groups; each edge must cross between adjacent groups, so graph must be **bipartite** (2-colorable). If any connected component has an odd cycle → return -1. For a connected bipartite component, assigning each node its BFS distance from a chosen root and grouping by distance + 1 produces valid groups (edges only connect same/adjacent distance layers because BFS distances differ by ≤1). To maximize groups, choose the root with largest eccentricity (farthest node distance) — equivalently compute the maximum shortest-path distance from every node via BFS and take max + 1. Sum this over components.

**Correctness.** Bipartite coloring detects odd cycles necessary for valid grouping. BFS layers always satisfy edges connecting layers differing by exactly 1? In an undirected graph BFS distances differ by at most 1 and edges never connect same parity in bipartite graph; same layer edges would connect nodes of same distance parity, impossible in bipartite (BFS parity equals 2-coloring), so every edge connects layer `d` and `d+1` or `d-1`, satisfying requirement. Maximizing max layer index = eccentricity + 1 over root choices yields max groups; components independent, so sum.

**Complexity.** BFS from each node per component: `O(sum V_c * (V_c + E_c))`, with total n ≤ 500 fine; memory O(V+E).

**Rust notes.** Build adjacency `Vec<Vec<usize>>`; `color: Vec<i32>` (-1,0,1) via BFS per component collecting nodes; then for each node in component BFS distances using reused `Vec<usize>` array (or `VecDeque`); max distance + 1; answer `i32`/`usize`; avoid recursion.

**Self-check:** disconnected components, path chain, star, odd cycle, complete bipartite graph.
