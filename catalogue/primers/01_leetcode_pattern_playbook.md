# LeetCode & Problem-Solving Pattern Playbook

A terminal-friendly field manual for turning unfamiliar algorithmic problems
into clean, bug-free Rust solutions. Focus on *invariants*, not memorization.

---

## 1. Constraints -> Complexity Map

Assuming ~`10^8` simple operations per second (Rust release builds handle more,
but judge time limits leave little margin for high constant factors).

| Max Input `N` | Target Time | Typical Algorithm / Pattern Family |
| :--- | :--- | :--- |
| `<= 10` | `O(N!)` | Permutations, TSP brute force, backtracking |
| `<= 16..20` | `O(2^N * N)` | Bitmask DP, meet-in-the-middle (`2^(N/2)`) |
| `<= 40` | `O(2^(N/2))` | Meet-in-the-middle, split + sort/hash |
| `<= 100` | `O(N^4)` | 4D DP, small graph / geometry brute force |
| `<= 400..500` | `O(N^3)` | Floyd-Warshall, interval DP, Gaussian elim |
| `<= 2_000..5_000` | `O(N^2)` | 2D DP, quadratic graph/pair checks, LCA naive |
| `<= 10^5` | `O(N sqrt N)` | Mo's algorithm, sqrt decomposition, block DP |
| `<= 2*10^5` | `O(N log N)` | Sorting, heap, SegTree/BIT, Dijkstra, DSU |
| `<= 10^6..10^7` | `O(N)` | Two pointers, sliding window, KMP/Z, mono stack |
| `<= 10^9..10^18` | `O(log N)` | Binary search on answer, matrix exp, math |
| Any huge `N` | `O(1)` | Closed form, parity, pigeonhole, bit trick |

Rule of thumb: `log2(10^9) ~ 30`, `log2(10^18) ~ 60`. Two `O(N log N)` sorts
usually beat a clever `O(N)` hashmap with poor cache locality.

---

## 2. The 5-Step Solve Protocol

```text
[1. Restate] -> [2. Brute Force] -> [3. Invariant] -> [4. Trace] -> [5. Edges]
  examples        bottleneck          pattern         dry run       checklist
```

1. **Restate & build examples.** Rewrite the goal in one sentence. Identify
   input types, monotonicity, sortedness, uniqueness, and graph properties.
   Write one tiny example and one adversarial example (duplicates, zeros).
2. **Brute force & bottleneck.** State the naive complexity immediately. Name
   the *exact* wasted work: repeated subarray sums? Re-scanning a sorted
   range? Recomputing overlapping subproblems? Finding the global min again?
3. **Pattern & invariant.** Match the bottleneck to a pattern below. Write the
   one-line invariant in a comment *before* coding. If you cannot state why
   it never skips the optimal answer, do not start typing.
4. **Dry-run trace.** Hand-execute your pseudocode on the tiny example, tracking
   every loop index (`l`, `r`, `mid`) and state variable. Confirm termination.
5. **Edge-case checklist.** Run through Section 4 before hitting submit.

---

## 3. The 15 Core Patterns

### Pattern 1: Two Pointers
- **Spot it:** Sorted array, pairs/triples summing to target, palindrome,
  partitioning in-place, merging two sorted sequences.
- **Invariant:** Outside `[l, r]`, every pair with the discarded endpoint is
  provably impossible or strictly worse than the current best.
- **Rust trap:** `r -= 1` when `r == 0` panics (`usize` underflow). Loop on
  `while l < r` and check before decrementing.
```rust
fn two_sum_sorted(a: &[i64], target: i64) -> Option<(usize, usize)> {
    let (mut l, mut r) = (0, a.len().checked_sub(1)?);
    while l < r {
        match (a[l] + a[r]).cmp(&target) {
            std::cmp::Ordering::Less => l += 1,
            std::cmp::Ordering::Greater => r -= 1,
            std::cmp::Ordering::Equal => return Some((l, r)),
        }
    }
    None
}
```
### Pattern 2: Sliding Window
- **Spot it:** Contiguous subarray/substring with length/sum/distinct-count
  constraint; *non-negative* elements or monotonic window property.
- **Invariant:** After the inner `while` finishes, `[l..=r]` is the largest
  (or smallest) valid window ending at `r`. Each index enters & leaves once.
- **Rust trap:** With negative numbers, sum is non-monotonic — switch to
  prefix sums + hashmap or monotonic deque. Count ASCII with `[usize; 256]`.
```rust
fn longest_at_most_k_sum(a: &[u64], k: u64) -> usize {
    let (mut l, mut sum, mut best) = (0usize, 0u64, 0usize);
    for (r, &x) in a.iter().enumerate() {
        sum += x;
        while sum > k && l <= r { sum -= a[l]; l += 1; }
        best = best.max(r + 1 - l);
    }
    best
}
```
### Pattern 3: Prefix Sum & Difference Array
- **Spot it:** Many static range-sum queries, "subarrays with sum = k", or
  many range-add updates followed by one final read.
- **Invariant:** `pref[i] = sum(a[0..i])` with `pref[0] = 0`, so
  `sum(l..r) = pref[r] - pref[l]`. Diff array `d[l]+=v; d[r]-=v` restores `a`.
- **Rust trap:** Use `a.len() + 1` length and `i64` to avoid overflow. Seed
  frequency map with `(0, 1)` for subarrays starting at index 0.
```rust
fn count_subarrays_sum_k(a: &[i64], k: i64) -> i64 {
    let mut freq = std::collections::HashMap::from([(0i64, 1i64)]);
    let (mut pref, mut ans) = (0i64, 0i64);
    for &x in a {
        pref += x;
        ans += freq.get(&(pref - k)).copied().unwrap_or(0);
        *freq.entry(pref).or_insert(0) += 1;
    }
    ans
}
```
### Pattern 4: Monotonic Stack & Queue
- **Spot it:** "Next greater/smaller element", largest rectangle in histogram,
  stock span, sliding-window max/min in `O(N)`.
- **Invariant:** Stack/deque stores *indices* whose values are strictly
  monotonic. Popped items are permanently dominated by the incoming element.
- **Rust trap:** Store `usize` indices, not values, so you can compute widths
  and expire out-of-window elements from `VecDeque::front()`.
```rust
fn next_greater(a: &[i64]) -> Vec<Option<usize>> {
    let (mut ans, mut st) = (vec![None; a.len()], Vec::<usize>::new());
    for (i, &x) in a.iter().enumerate() {
        while let Some(&j) = st.last() {
            if a[j] < x { ans[j] = Some(i); st.pop(); } else { break; }
        }
        st.push(i);
    }
    ans
}
```
### Pattern 5: Binary Search on Answer
- **Spot it:** "Minimize the maximum" or "maximize the minimum", feasibility
  predicate `ok(x)` flips from `false..false` to `true..true` (or reverse).
- **Invariant:** Maintain half-open invariant `!ok(lo_bad)` and `ok(hi_good)`.
  When `lo == hi`, it is the exact boundary.
- **Rust trap:** `lo + (hi - lo) / 2` avoids overflow. For floats, loop a
  fixed `80..100` iterations instead of `while hi - lo > eps`.
```rust
fn first_true(mut lo: i64, mut hi: i64, mut ok: impl FnMut(i64) -> bool) -> i64 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if ok(mid) { hi = mid; } else { lo = mid + 1; }
    }
    lo
}
```
### Pattern 6: BFS, DFS, Topological Sort & 0-1 BFS
- **Spot it:** Unweighted shortest path (BFS), components/cycles/bridges (DFS),
  DAG dependency ordering (Kahn's topo), edge weights in `{0, 1}` (0-1 BFS).
- **Invariant:** BFS deque/queue processes vertices in non-decreasing distance.
  0-1 BFS pushes weight-0 neighbors to `front` and weight-1 to `back`.
- **Rust trap:** Mark `dist` *when pushing*, not popping (else duplicates blow
  up memory). For deep graphs (`N = 10^5`), use iterative DFS to avoid stack overflow.
```rust
fn bfs01(adj: &[Vec<(usize, usize)>], src: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX / 2; adj.len()];
    let mut dq = std::collections::VecDeque::from([src]);
    dist[src] = 0;
    while let Some(u) = dq.pop_front() {
        for &(v, w) in &adj[u] {
            if dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                if w == 0 { dq.push_front(v); } else { dq.push_back(v); }
            }
        }
    }
    dist
}
```
### Pattern 7: Disjoint Set Union (DSU)
- **Spot it:** Dynamic connectivity, Kruskal MST, merging equivalence classes,
  cycle detection in undirected graphs, offline queries adding edges over time.
- **Invariant:** `parent[r] == r` at roots; `size[r]` holds component size.
  Path halving + union by size yields `O(alpha(N))` amortized per op.
- **Rust trap:** Always call `find(u)` before inspecting `size[u]`. Do not
  compress paths if you need rollback (undo stack).
```rust
struct Dsu { p: Vec<usize>, sz: Vec<usize> }
impl Dsu {
    fn new(n: usize) -> Self { Self { p: (0..n).collect(), sz: vec![1; n] } }
    fn find(&mut self, mut x: usize) -> usize {
        while self.p[x] != x { self.p[x] = self.p[self.p[x]]; x = self.p[x]; }
        x
    }
    fn unite(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b { return false; }
        if self.sz[a] < self.sz[b] { std::mem::swap(&mut a, &mut b); }
        self.p[b] = a; self.sz[a] += self.sz[b]; true
    }
}
```
### Pattern 8: Heaps & Sweep-Line
- **Spot it:** Top-K, streaming median (two heaps), task scheduling, interval
  overlap counts, skyline, event simulation along coordinate axis.
- **Invariant:** At sweep coordinate `x`, active structure holds *exactly* the
  intervals with `start <= x < end`. Sort end-events before start-events on ties
  for half-open intervals `[start, end)`.
- **Rust trap:** `BinaryHeap` is a *max-heap*. Wrap in `std::cmp::Reverse` for
  a min-heap. Avoid `f64` inside heaps (doesn't impl `Ord`).
```rust
fn max_overlap(intervals: &[(i64, i64)]) -> i64 {
    let mut ev = Vec::with_capacity(intervals.len() * 2);
    for &(l, r) in intervals { ev.push((l, 1i64)); ev.push((r, -1i64)); }
    ev.sort_unstable(); // (x, -1) naturally sorts before (x, +1)
    let (mut cur, mut best) = (0i64, 0i64);
    for (_, delta) in ev { cur += delta; best = best.max(cur); }
    best
}
```
### Pattern 9: Backtracking & Pruning
- **Spot it:** `N <= 16..20`, enumerate all valid combinations/partitions,
  N-Queens, Sudoku, word search, exact cover.
- **Invariant:** Every recursive call maintains a valid partial assignment and
  restores exact state on return. Prune by feasibility, symmetry, and bounds.
- **Rust trap:** Use bitmasks (`u32`/`u64`) for used flags instead of `HashSet`.
  Sort candidates first to prune early and skip duplicates via `i > start && a[i] == a[i-1]`.
```rust
fn subsets_sum(a: &[i64], i: usize, rem: i64, cur: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
    // Assumes a[k] >= 0 so rem < 0 is safe to prune.
    if rem == 0 { out.push(cur.clone()); return; }
    if rem < 0 || i == a.len() { return; }
    cur.push(a[i]); subsets_sum(a, i + 1, rem - a[i], cur, out); cur.pop();
    subsets_sum(a, i + 1, rem, cur, out);
}
```
### Pattern 10: Dynamic Programming (6 Flavors)
- **Spot it:** Optimal substructure + overlapping subproblems ("min cost",
  "count ways", "is it possible", decisions depend on small summary state).
- **Flavors:** `1D` (house robber, LIS `O(N log N)`), `2D` (knapsack, LCS,
  edit distance), `Interval` (`dp[l][r]` matrix chain / burst balloons),
  `Bitmask` (`dp[mask][last]` for `N <= 20`), `Digit` (`pos, tight, state`),
  `Tree` (post-order merge child subtrees, rerooting for all-roots answers).
- **Invariant:** States form a DAG; every transition reads strictly smaller
  states. Define `dp[state]` in plain English *before* writing transitions.
- **Rust trap:** Watch `i64::MAX / 2` sentinel to avoid overflow on `dp + cost`.
  0/1 knapsack iterates weight **backwards**; unbounded iterates **forwards**.
```rust
fn knapsack_01(items: &[(usize, i64)], cap: usize) -> i64 {
    let mut dp = vec![0i64; cap + 1];
    for &(w, v) in items {
        for c in (w..=cap).rev() { dp[c] = dp[c].max(dp[c - w] + v); }
    }
    dp[cap]
}
```
### Pattern 11: Strings (Trie, KMP, Z-Function, Manacher)
- **Spot it:** Prefix lookup/XOR max (Trie), exact pattern match / period
  (KMP prefix fn `pi` or Z-array), all palindromic radii in `O(N)` (Manacher).
- **Invariant:** `z[i]` = longest common prefix of `s` and `s[i..]`, reusing
  the rightmost Z-box `[l, r)`. `pi[i]` = longest proper prefix == suffix of `s[..=i]`.
- **Rust trap:** Work on `s.as_bytes()` for ASCII (`O(1)` indexing). Converting
  `s.chars().collect::<Vec<_>>()` is needed only for multi-byte Unicode.
```rust
fn z_func(s: &[u8]) -> Vec<usize> {
    let (n, mut z) = (s.len(), vec![0usize; s.len()]);
    let (mut l, mut r) = (0usize, 0usize);
    for i in 1..n {
        if i < r { z[i] = (r - i).min(z[i - l]); }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] { z[i] += 1; }
        if i + z[i] > r { l = i; r = i + z[i]; }
    }
    z
}
```
### Pattern 12: Fenwick Tree (BIT) & Segment Tree
- **Spot it:** Point update + range query in `O(log N)` (BIT for invertible
  ops like `+`/`^`; SegTree for any associative monoid like `min`/`max`/GCD).
  Range update + range query -> lazy SegTree or dual BIT.
- **Invariant:** BIT `bit[i]` covers `(i - (i & -i), i]` (1-indexed).
- **Rust trap:** Never pass `i == 0` into a BIT loop (`0 & 0 == 0` loops forever).
```rust
struct Bit(Vec<i64>);
impl Bit {
    fn new(n: usize) -> Self { Self(vec![0; n + 1]) }
    fn add(&mut self, mut i: usize, v: i64) {
        while i < self.0.len() { self.0[i] += v; i += i & i.wrapping_neg(); }
    }
    fn sum(&self, mut i: usize) -> i64 {
        let mut s = 0;
        while i > 0 { s += self.0[i]; i -= i & i.wrapping_neg(); }
        s
    }
}
```
### Pattern 13: Shortest Path & Max Flow
- **Spot it:** Non-negative weights -> Dijkstra `O(E log V)`. Negative edges ->
  Bellman-Ford / SPFA. All-pairs small `V` -> Floyd-Warshall. Bipartite matching,
  min-cut, edge-disjoint paths -> Dinic max flow (`O(E sqrt V)` on unit nets).
- **Invariant:** Dijkstra pops `u` only if `d == dist[u]`; stale entries in the
  heap are skipped immediately. Never revisit finalized vertices.
- **Rust trap:** Forget the stale-entry check `if d != dist[u] { continue; }`
  and you degrade to `O(E^2)`. Watch `dist[u] + w` overflow with `i64::MAX / 4`.
```rust
fn dijkstra(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<i64> {
    use std::{cmp::Reverse, collections::BinaryHeap};
    let mut dist = vec![i64::MAX / 4; adj.len()];
    let mut pq = BinaryHeap::from([Reverse((0i64, src))]);
    dist[src] = 0;
    while let Some(Reverse((d, u))) = pq.pop() {
        if d != dist[u] { continue; }
        for &(v, w) in &adj[u] {
            if d + w < dist[v] { dist[v] = d + w; pq.push(Reverse((d + w, v))); }
        }
    }
    dist
}
```
### Pattern 14: Computational Geometry
- **Spot it:** Collinearity, point-in-polygon, convex hull (Andrew's monotone
  chain), line segment intersection, closest pair of points.
- **Invariant:** Use the 2D cross product `(b - a) x (c - a)` in `i64`/`i128`:
  `> 0` left turn, `== 0` collinear, `< 0` right turn. Stay integer as long as possible.
- **Rust trap:** Multiply two `i64` diffs -> cast to `i128` first to prevent overflow.
```rust
fn cross(o: (i64, i64), a: (i64, i64), b: (i64, i64)) -> i128 {
    let (ax, ay) = (a.0 as i128 - o.0 as i128, a.1 as i128 - o.1 as i128);
    let (bx, by) = (b.0 as i128 - o.0 as i128, b.1 as i128 - o.1 as i128);
    ax * by - ay * bx
}
```
### Pattern 15: Greedy Exchange Argument
- **Spot it:** Scheduling intervals, assigning tasks to deadlines, minimizing
  weighted completion time, Huffman merging, coin systems with clean ratios.
- **Invariant:** Take any optimal solution `OPT` that disagrees with greedy.
  Swap the first disagreeing pair into greedy order; prove `cost` never worsens.
- **Rust trap:** Test your comparator carefully: in `sort_by`, always satisfy
  strict weak ordering (no `<=`). Interval scheduling sorts by **end time**.
```rust
fn max_non_overlapping(mut ivs: Vec<(i64, i64)>) -> usize {
    ivs.sort_unstable_by_key(|&(_, r)| r);
    let (mut last_end, mut count) = (i64::MIN, 0usize);
    for (l, r) in ivs {
        if l >= last_end { count += 1; last_end = r; }
    }
    count
}
```

---

## 4. Rust-Specific Edge-Case Checklist

- [ ] **`usize` underflow:** `a.len() - 1`, `r - 1`, `i - step`. Use
      `checked_sub`, `saturating_sub`, or guard `if i >= step`.
- [ ] **Empty & single-element input:** `[]`, `[x]`, `""`, 1-node graph, `k = 0`.
- [ ] **Integer overflow:** Use `i64`/`i128`, `checked_mul`, `(a as i128 * b as i128 % M) as i64`.
- [ ] **Modulo negatives:** `(-1) % M == -1` in Rust; use `x.rem_euclid(M)`.
- [ ] **UTF-8 bytes vs chars:** `s.len()` counts bytes; use `s.as_bytes()` (ASCII) or `.chars()`.
- [ ] **Duplicates:** Check strict vs non-strict comparisons, tie-breaks, dedup.
- [ ] **Disconnected graphs & self-loops:** Loop `for u in 0..n`; handle `u == v`.
- [ ] **Negative weights / cycles:** Never Dijkstra; watch for `-inf` cycles.
- [ ] **Recursion depth:** Rewrite DFS iteratively when depth can reach `10^5`.
- [ ] **`first_true` sentinel:** If `ok` can be false on `[lo, hi]`, search `[lo, hi + 1]` and check result `<= hi`.
