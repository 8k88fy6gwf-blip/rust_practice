# Walkthroughs 1 — Arrays, Strings, Search & Geometry

Full solution walkthroughs: intuition → optimal approach → correctness invariant → complexity → Rust implementation notes → alternatives/self-check. Try each problem first with [`../HINTS.md`](../HINTS.md), then read here.

---

## 4. Median of Two Sorted Arrays

**Intuition → optimal.** Merging is `O(m+n)`, but we only need the median position. Binary search the number `i` of elements taken from the shorter array `A`; then `j = half - i` come from `B`, where `half = (m+n+1)/2`. A partition is valid when `leftA <= rightB` and `leftB <= rightA`. If `leftA > rightB`, take fewer from A (`hi = i-1`); otherwise take more (`lo = i+1`).

**Correctness.** The valid partition separates the smallest `half` elements from the rest, so the median is `max(leftA, leftB)` (odd total) or the average of that and `min(rightA, rightB)` (even). Searching over `i ∈ [0, m]` with `j` bounds guaranteed finds it.

**Complexity.** `O(log(min(m,n)))` time, `O(1)` space.

**Rust notes.** Use `i32::MIN`/`i32::MAX` sentinels for empty sides; `usize` subtraction underflows at `i == 0` (use `if i == 0`), convert to `f64` only at the end. A merge-based solution is simpler but slower; k-th element in two arrays is the same partition idea.

**Self-check:** empty `A`, all `A < B`, all `B < A`, duplicates, even/odd totals.

---

## 42. Trapping Rain Water

**Intuition → optimal.** Water above index `i` is `min(max_left, max_right) - height[i]`. Instead of precomputing both maxima, scan inward with two pointers: maintain `left_max`, `right_max`. Move the pointer on the **lower** side; its water is determined by its side maximum because the other side's max is at least as large. Add `max(0, side_max - h[i])` and advance/increment that pointer.

**Correctness invariant.** At each step, the smaller-side maximum bounds the water on that side regardless of the unprocessed interior; moving inward never discards a position before its water is counted.

**Complexity.** `O(n)` time, `O(1)` space.

**Rust notes.** Keep `l: usize, r: usize` with `while l < r`, update maxima with `h[l].max(left_max)`, compute with `i32`/`i64` (sum can exceed i32: n up to 2e4 * 1e5 = 2e9 near i32 max — use i64 for safety). Alternative: monotonic stack (O(n) space) or prefix/suffix arrays (simpler proof, O(n) space).

**Self-check:** non-increasing, non-decreasing, single column, plateaus, zero heights.

---

## 84. Largest Rectangle in Histogram

**Intuition → optimal.** For each bar as the minimum height of a rectangle, we need the nearest strictly smaller bar on the left and right. A **monotonic increasing stack of indices** finds both in one pass: when a lower bar `h[i]` arrives, pop taller bars `top`; their right boundary is `i` and left boundary is the new stack top after popping, so width = `i - stack_top - 1`; area = `h[top]*width`. Push each index; use a sentinel bar of height 0 at the end to flush.

**Correctness.** Any maximal rectangle has a minimum-height bar `top`; when `top` is popped, all bars between the previous smaller and `i` are ≥ `h[top]`, so width is maximal for that height. Each index pushed/popped once.

**Complexity.** `O(n)` time, `O(n)` stack.

**Rust notes.** `Vec<usize>` stack; avoid empty-stack underflow by computing `left = stack.last().copied().unwrap_or(usize::MAX)` width formula `if stack.empty { i } else { i - stack.last() - 1 }`. If appending sentinel 0, iterate `0..=n` with `height_at(i)`.

**Alternatives:** divide-and-conquer O(n log n), brute O(n²). **Self-check:** all equal, strictly increasing, strictly decreasing, zeros.

---

## 85. Maximal Rectangle

**Intuition → optimal.** Process rows top to bottom maintaining `heights[c]` = number of consecutive `'1'`s ending at the current row in column `c`. Each row then becomes a histogram, and the largest rectangle ending at that row is exactly problem 84 on `heights`. Take the max over all rows.

**Correctness.** For a fixed bottom row, every all-ones rectangle corresponds to a contiguous column range whose minimum height is ≥ its row height; problem 84 enumerates all such heights. Taking max over rows covers every rectangle's bottom row.

**Complexity.** `O(rows * cols)` time, `O(cols)` extra space.

**Rust notes.** Iterate `matrix[row].as_bytes()` to update heights; reuse a stack vector across rows (clear, don't reallocate each row) if desired. Watch `0/1` char vs byte.

**Self-check:** all ones, all zeros, single row/column, alternating pattern.

---

## 239. Sliding Window Maximum

**Intuition → optimal.** Maintain a **monotonic decreasing deque of indices**. For each right index `i`: pop from the back while `nums[back] <= nums[i]` (newer larger element dominates older smaller ones for every future window); push `i`; pop from the front while `front <= i - k` (expired). The front is the window max once `i >= k-1`.

**Correctness.** Deque indices are increasing and values decreasing. Any index removed from the back cannot become max while a newer ≥ element is in the window; front is always valid and is the largest in current window.

**Complexity.** `O(n)` time, `O(k)` deque.

**Rust notes.** `VecDeque<usize>`; index `nums[*dq.back().unwrap()]`; avoid `i32` index sentinels. Alternatives: max-heap with lazy deletion O(n log n) or prefix/suffix block max O(n).

**Self-check:** k=1, k=n, duplicates, decreasing array.

---

## 862. Shortest Subarray with Sum at Least K

**Intuition → optimal.** Prefix sums `P[0]=0`, `P[i+1]=P[i]+nums[i]`. Need shortest `i<j` with `P[j]-P[i] >= K`. Maintain a deque of candidate indices with **strictly increasing prefix sums**:
- While front satisfies `P[j]-P[front] >= K`, record `j-front` and pop front (later `j` gives longer, so front won't improve).
- While back has `P[back] >= P[j]`, pop back (current index is later and has smaller prefix, so dominates back for all future endpoints).
- Push `j`.

**Why deque (not sliding window)?** Values can be negative, so prefix sums are not monotone; dominated starts remain safely discardable by the two rules.

**Correctness.** Every indices removed from front can pair only with future `j` yielding longer length; removing from back removes strictly dominated starts. Thus all potentially optimal pairs are considered before one endpoint is discarded.

**Complexity.** `O(n)` time, `O(n)` deque.

**Rust notes.** Use `i64` for all prefix values and `K` (sums can overflow `i32`, e.g., 2e9). `VecDeque<usize>`.

**Self-check:** negative numbers, k=0? (K≥1), no valid subarray → -1, single element, all positive.

---

## 410. Split Array Largest Sum

**Intuition → optimal.** The answer `T` is monotone: if `T` is feasible, any larger `T` is feasible. Binary search `T` in `[max(nums), sum(nums)]`. Feasibility: greedily pack elements into segments without exceeding `T`; with positive integers greedy minimizes the number of segments, so feasible iff greedy segment count ≤ k.

**Correctness.** Greedy proof: for a fixed `T`, each segment is extended as far as possible; any partition's first segment cannot end later, induction shows greedy uses ≤ any other partition's segments. Therefore `count ≤ k` exactly captures feasibility. Binary search monotonicity gives minimal feasible `T`.

**Complexity.** `O(n log(sum − max))` time, `O(1)` space.

**Rust notes.** Use `i64` sums to avoid overflow (n up to 1000, nums up to 1e6, sum ≤1e9 fits i32 but i64 is safer). Binary search with `lo + (hi-lo)/2`; check feasibility early when count exceeds `k`.

**Self-check:** k=1, k=n, zeros, large values.

---

## 719. Find K-th Smallest Pair Distance

**Intuition → optimal.** Sort the array. Binary search distance `d`; count pairs `(i,j)`, `i<j`, with `nums[j]-nums[i] <= d`. Since sorted, for each `j` find the smallest valid `i` with a moving pointer (window is monotone), count `j - i`; total count is monotone in `d`. Find the smallest `d` with count ≥ k.

**Correctness.** If a distance `d` has at least `k` pairs with distance ≤ d, then the k-th smallest distance is ≤ d; binary search converges to the smallest such d, which must equal some pair distance, hence the k-th smallest.

**Complexity.** `O(n log n)` sort + `O(n log(max-min))`; space O(1) beyond sorting.

**Rust notes.** Use `i64` differences (`nums[j] as i64 - nums[i] as i64`); count as `i64` (n up to 1e4, pairs up to 5e7 fits i32 but use i64). Upper bound `nums[n-1]-nums[0]`.

**Alternatives:** min-heap generating pairs O(k log n) (good for small k); **Self-check:** all equal (answer 0), k=n*(n-1)/2, duplicates.

---

## 149. Max Points on a Line

**Intuition → optimal.** For each anchor `i`, count points sharing each slope to `i`. Slope must be normalized: `dy = y_j - y_i`, `dx = x_j - x_i`; divide both by `g = gcd(|dy|,|dx|)`; canonicalize sign so `dx > 0` or (`dx == 0 && dy > 0`). Count duplicates (`dx==0 && dy==0`) separately and add them to every slope's count. Max over anchors (at least 1; if all duplicates, n).

**Correctness.** Two points lie on same line through anchor iff normalized slopes equal (including vertical). Duplicates lie on every such line, so they add to each slope group. Every line has some anchor point, so max over anchors is global max.

**Complexity.** `O(n²)` time, `O(n)` map space per anchor.

**Rust notes.** `HashMap<(i32,i32), i32>`; `gcd` helper on absolute values; watch `scope` when map empty: initialize best=1 or duplicates count. Coordinates small but use `i64` differences if bounds unknown.

**Self-check:** all same point, collinear, vertical line, two points, negative coordinates.

---

## 218. The Skyline Problem

**Intuition → optimal.** Sweep line over x. Each building `[l, r]` at height `h` produces events `(l, Start, h)` and `(r, End, h)`. Sort events by `x`, and at equal `x` process **start before end** (so height at that x includes new buildings before dropping old ones). Maintain a multiset of active heights; current skyline height is its max. Emit a key point whenever max height changes after processing all events at an x.

**Correctness.** Between consecutive event x-coordinates, active building set and max height are constant, so the skyline is flat; recording changes at event coordinates yields exactly the upper envelope of rectangles. Start-before-end ordering handles adjacent buildings correctly.

**Complexity.** `O(n log n)` time, `O(n)` space.

**Rust notes.** Events as `(x, type, height)` where `type 0 = start, 1 = end` so tuple sorting handles tie order. Multiset via `BTreeMap<i32, usize>` counts (remove key at count 0; max via `last_key_value`) or `BinaryHeap` with lazy counts. Convert key points `(x,h)` into LeetCode's corner list: for each key point `(x,h)`, push `(x, prev_h)` first (if changed) and update; final points include trailing `(x, prev_h)`? Use standard construction: emit `[x, prev_height]` before updating, then set `prev_height = h`; append final `[last_x, 0]`? Check expected skyline vertices: algorithm outputs key points `(x, height_after)`; convert by adding `(x, old_height)` at each change and finally `(last_x, 0)`? In practice store key points and expand to corner points (`[x, old_h]`, `[x, new_h]`) deduping consecutive equal heights.

**Self-check:** single building, touching buildings, nested buildings, equal heights, same start/end coordinates.

---

*Next: [`02_dp_graphs.md`](02_dp_graphs.md) (DP + graphs) and [`03_structures_strings_greedy.md`](03_structures_strings_greedy.md) (design, strings, backtracking/greedy).*
