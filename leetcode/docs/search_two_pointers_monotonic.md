# Search, Two Pointers & Monotonic Structures — Theory & Rust Twists

This family replaces nested loops with **monotone invariants** or **binary search on a monotone predicate**. The key question is always: *what invariant lets a pointer only move forward, or what predicate is monotone so binary search is valid?*

## 1. Two pointers

- **Opposite ends:** move the pointer with the worse constraint; e.g. **42 Trapping Rain Water** — water at the lower side is determined by that side's running max; advance lower pointer. Also **4 Median of Two Sorted Arrays** uses binary search on partitions rather than simple two pointers.
- **Same direction / sliding window:** maintain window `[left,right]` and window state (sum, counts, distinct). When constraint breaks, advance left until valid; count subarrays with `right-left+1` or use monotonic deque.
- **Merging sorted sequences:** **88?** not in this list, but **632 Smallest Range** is a k-way merge (heap), **321 Create Maximum Number** merges subsequences greedily.
- Correctness: each step must discard a provably impossible region (monotonicity), not just "try moves".

## 2. Monotonic stack

- Maintains stack of indices with monotone values (increasing for next-smaller/rectangle problems).
- Pop condition encodes when an element's contribution is finalized.
- **84 Largest Rectangle in Histogram:** stack of increasing heights; when shorter bar appears, pop bar and width = `i - new_top - 1`; sentinel 0 flushes stack. Each index pushed/popped once → O(n).
- **85 Maximal Rectangle:** maintain histogram heights row by row, run the same stack per row → O(rows·cols).
- **32 Longest Valid Parentheses:** stack of indices of unmatched parens; pop on `)` and compute span.
- **42 Trapping Rain Water** can also be solved with monotonic stack (pop lower bars when taller bar appears).
- **Transfers to:** next greater/smaller element, daily temperatures, stock span, sum of subarray minimums, largest rectangle in binary matrix.

## 3. Monotonic deque

- Sliding window extremes in O(n): keep indices with monotone decreasing values for max.
- **239 Sliding Window Maximum:** remove back while new value ≥ back; remove front if out of window; front is max.
- **862 Shortest Subarray with Sum at Least K:** prefix sums + deque of increasing prefix indices; while `P[i]-P[front] >= k`, update length and pop front; pop back while `P[back] >= P[i]` (dominated future starts). Handles negative numbers where a naive sliding window fails.
- Invariant: elements removed from back can never be optimal for a future window because a newer element dominates them; elements removed from front are expired or already used.

## 4. Binary search

### 4.1 On sorted arrays / rotated arrays
- **4 Median of Two Sorted Arrays:** binary search partition in shorter array; compare boundary elements.
- **154 Find Minimum in Rotated Sorted Array II:** handle duplicates by shrinking `hi` when `nums[mid]==nums[hi]`; worst case O(n) due to duplicates, otherwise O(log n).

### 4.2 On the answer (monotone feasibility predicate)
Template:
```text
lo = minimum possible answer, hi = maximum possible answer
while lo < hi:
    mid = lo + (hi - lo) / 2
    if feasible(mid): hi = mid
    else:             lo = mid + 1
return lo
```
- **410 Split Array Largest Sum:** feasible(T) = greedy segments count ≤ k.
- **719 Find K-th Smallest Pair Distance:** feasible(d) = number of pairs with diff ≤ d ≥ k (two pointers after sorting).
- **2141 Maximum Running Time of N Computers:** feasible(t) = `sum min(battery,t) ≥ n*t`.
- **1723 Minimum Time to Finish All Jobs:** feasible(T) via backtracking assignment with pruning (not a greedy predicate).
- **887 Super Egg Drop:** smallest moves t with `sum C(t,i) >= n`; binary search/iterate.
- **Pitfalls:** midpoint overflow (`lo + (hi-lo)/2`); choosing the wrong inclusive/exclusive bound; predicate must be monotone (if T feasible, larger T feasible). For "maximize feasible", use upper-mid `(lo+hi+1)/2`.

## 5. Prefix sums, Fenwick trees, and merge-based counting

- **Prefix sums:** convert subarray sum constraints into pair-difference constraints.
  - **862** with monotonic deque.
  - **1074 Number of Submatrices That Sum to Target:** fix row pairs, compress columns, count subarrays sum target with hash map `{0:1}`.
  - **327 Count of Range Sum** and **493 Reverse Pairs:** merge sort counts cross pairs with two pointers; **315 Count Smaller After Self** uses Fenwick after coordinate compression.
- **Fenwick/BIT intuition:** point update + prefix query in O(log n) on indices; coordinate-compress values first. `BIT` array 1-indexed, `i += i & -i` for update, `i -= i & -i` for query.
- **Dominance/range counting:** merge-sort counting is a simple offline alternative to BIT; both O(n log n).

## 6. Pigeonhole buckets

- **164 Maximum Gap:** with n values across range R, max adjacent sorted gap ≥ ceil(R/(n-1)). Bucket values by that width; answer is gap between non-empty bucket max and next bucket min. O(n) time, O(n) space. Theory: pigeonhole principle guarantees no two consecutive sorted values in the same bucket can produce a larger gap than the bucket width.

## 7. Weighted median / convex minimization

- **2448 Minimum Cost to Make Array Equal:** minimize `sum |a_i - x| * cost_i`. The objective is convex piecewise-linear; minimum at any weighted median where cumulative weight crosses half of total. Sort pairs by value, accumulate costs, choose crossing point, compute cost with `i64`.

## Rust twists

- **`VecDeque` for monotonic deque:** index values stored as `usize`; compare via `nums[*dq.back().unwrap()]`. Avoid `i32` index sentinels; use `while let Some(&back)=dq.back()`.
- **Monotonic stack borrows:** collect indices in `Vec<usize>`; index `heights` immutably; no borrow conflicts. For generic "pop until value condition", write a helper or explicit loops.
- **Binary search helpers:** `slice::partition_point(|&x| x <= target)` for lower/upper bounds on sorted slices (stable, clean); custom while loops for answer-space binary search. `usize` midpoint `lo + (hi - lo) / 2` avoids overflow (not an issue on 64-bit but good practice).
- **Fenwick tree:**
  ```rust
  fn add(bit: &mut [usize], mut i: usize, v: usize) { while i < bit.len() { bit[i] += v; i += i & i.wrapping_neg(); } }
  fn sum(bit: &[usize], mut i: usize) -> usize { let mut s=0; while i>0 { s += bit[i]; i -= i & i.wrapping_neg(); } s }
  ```
  Rust's unsigned `i.wrapping_neg()` or `(!i + 1)`; `i & (!i + 1)` is lowbit.
- **i64 for sums/differences:** prefix sums and `2*nums[j]` comparisons can overflow `i32`; cast before arithmetic (`nums[j] as i64 * 2`). Use `i64::MIN/4` sentinels so additions don't overflow.
- **Hash map prefix counting:** `HashMap<i64, i64>`; use `*map.get(&prefix).unwrap_or(&0)` or `entry(...).or_insert(0)`; remember to insert `{0:1}` before scanning.
- **Sorting closures:** `sort_unstable_by`, `sort_by(|a,b| a[0].cmp(&b[0]).then(b[1].cmp(&a[1])))` for custom orders (Russian Doll, gap).
- **Pigeonhole arithmetic:** compute bucket width with integer ceil `(diff + n - 2) / (n - 1)` using `i64`, not `f64`, to avoid float precision issues.

## C / Python contrasts

- **C:** prefix sums/fenwick need arrays; `int64_t` for overflow safety; `qsort` comparators are verbose; monotonic stack/deque arrays with manual head/tail indices; binary search `lo+hi` overflow theoretically possible with huge indices.
- **Python:** `bisect` for binary search/insertion, `collections.deque`, dict prefix counts, `heapq`; integers unbounded avoid overflow, but nested loops are slow — vectorization via sorting/prefix maps matters. `sortedcontainers` is third-party; use heaps or bisect lists if needed.
- **Rust:** `partition_point`, `BinaryHeap`, `BTreeMap`/`BTreeSet`, `VecDeque` give strong std building blocks; integer overflow is checked in debug (panics loudly) and wraps in release (danger) — explicit widening casts are the idiomatic fix.

## Checklist

- Is the pointer movement justified by a monotone invariant?
- For monotonic stack/deque: is each index pushed/popped at most once, and is the pop condition correct for ties?
- Binary search: is `feasible` truly monotone? Are bounds inclusive and is the midpoint type/sign safe?
- Prefix counts: initialize map with zero prefix; handle negative values (can't use sliding window naively).
- Overflow: sums, products (`*2`), indices; choose i64/i128.
- Ties: lexicographic smallest/largest or earliest index rules often decide correctness.

## Exercises

1. Derive the largest-rectangle pop-width formula and check it on `[2,1,5,6,2,3]`.
2. Why does 862 need a deque of prefix indices while 239 uses values in the deque? Compare the dominance arguments.
3. Implement 410's feasible check in one pass without allocating segments; prove monotonicity in T.
4. Convert 493 Reverse Pairs to Fenwick-tree counting and compare code/performance with merge sort.
5. In 164 Maximum Gap, prove the bucket-count bound if `diff` is not divisible by `n-1` when using integer ceiling.
