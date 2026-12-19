# Geometry, Sweep Line & Order Statistics — Theory & Rust Twists

This deep dive covers computational geometry primitives (orientation/cross product, convex hull, slope normalization), sweep-line event processing, and order-statistic/median techniques that recur in array problems.

## 1. Orientation and cross product

For points `a, b, c`:

```text
cross(a,b,c) = (b.x - a.x)*(c.y - a.y) - (b.y - a.y)*(c.x - a.x)
```

- `cross > 0`: `a→b→c` makes a counter-clockwise (left) turn.
- `cross < 0`: clockwise (right) turn.
- `cross == 0`: collinear.

**Overflow:** coordinates up to 1e4/1e9 multiply to 1e8/1e18; use `i64` and consider `i128` for unconstrained inputs. In C, `int` products overflow silently (UB); Python ints are exact; Rust debug panics on overflow but release wraps — always widen.

## 2. Convex hull (587 Erect the Fence)

Andrew's monotone chain:

1. Sort points lexicographically `(x, y)` and deduplicate.
2. Build lower hull left→right: while last two points plus new point make a non-left turn, pop. Append.
3. Build upper hull right→left similarly.
4. Concatenate lower and upper minus duplicate endpoints.

**Including collinear boundary points** (LeetCode 587): use `cross < 0` as pop condition instead of `cross <= 0` so collinear points stay on the hull; dedupe final result (repeated endpoints/duplicate points). If problem allows only extreme fence corners, `<= 0` discards collinear boundary points.

**Complexity:** O(n log n) sort + O(n) hull; correctness via monotonicity of turns. Edge cases: n ≤ 2, all points collinear, duplicate coordinates.

**Rust twist:** `struct Point { x: i32, y: i32 }` or tuple; implement `Ord`/sort_by with `(x,y)`; cross product function returning `i64`/`i128`; `dedup()` after sorting; final result dedup via `HashSet` or sorted set ordering (coordinates unique enough). LeetCode expects `Vec<Vec<i32>>` or `Vec<Point>` depending on API.

## 3. Slope normalization (149 Max Points on a Line)

For each anchor `i`, compute slope to every other point `j > i`:

- Handle duplicates (`dx==0 && dy==0`) separately: they lie on every line through the anchor, so add `duplicates` to each slope count.
- Vertical lines have `dx==0`: normalize to `(0, 1)` or `(1,0)` consistently.
- Otherwise reduce `(dy, dx)` by `g = gcd(|dy|, |dx|)`, then normalize sign: if `dx < 0` or (`dx==0 && dy<0`) negate both, so opposite directions hash same.
- Count map `HashMap<(i32,i32), i32>`; max count + duplicates; answer at least 1.

**Why normalize?** Two points with slope `2/4` and `1/2` must coincide; without gcd, map keys differ. Also `dx` zero divides by zero; vertical normalization handles it.

**Rust twist:** tuple `(i32,i32)` implements `Hash`; write `fn gcd(mut a:i32, mut b:i32)->i32 { a=a.abs(); b=b.abs(); while b!=0 { let r=a%b; a=b; b=r; } a }`; watch `i32::abs` overflow for `i32::MIN` (constraints avoid, or cast i64). Could also use `std::collections::HashMap<(i32,i32), i32>` and `entry` API.

**C / Python:** C needs custom hash/array for pairs + gcd; Python `math.gcd` and dict tuple keys make it concise.

## 4. Sweep line (218 Skyline Problem)

Events: for building `[l, r]` height `h`:

- `(l, Start, h)`, `(r, End, h)`; sort by `x`, with **start before end at same x** (process additions before removals so adjacent buildings at same x merge properly).
- Maintain active heights multiset and current max:
  - Rust options: `BTreeMap<i32, usize>` counts (remove key when count zero; max via `last_key_value`) or `BinaryHeap<i32>` max-heap + `HashMap` active counts/lazy deletion.
  - When max height changes after processing all events at an x, append `(x, new_max)`; avoid duplicate consecutive heights.
- Complexity: O(n log n).

**Rust twist:** Build events as `(i32, i32, i32)` where type 0=start, 1=end so natural tuple ordering sorts starts first at equal x (heights tie-break harmless). For multiset with `BTreeMap`: `*map.last_key_value().map(|(k,_)|k).unwrap_or(&0)`; decrement count, remove if zero. Output `Vec<Vec<i32>>` key points; key-height can be represented as `[x,y]` vertices as required by LeetCode (the skyline output is corner points, not intervals — map the height-change points accordingly: push `(x, prev_height)` before updating at each x, then height; skip equal heights).

**Alternative tools:** `BTreeSet` cannot hold duplicates; use count map or multiset with `(height,id)`. `BinaryHeap` lazy deletion needs a `HashMap<i32,i32>` of counts and pop stale maxes.

## 5. Pigeonhole bucket sort (164 Maximum Gap)

Sorted array gap problem with n up to 1e5; O(n log n) sorting is easy, but the hard O(n) solution uses the pigeonhole principle:

1. If n<2 return 0; find min/max. If max==min return max-min? return 0.
2. `gap = ceil((max-min)/(n-1))` integer `(diff + (n-2)) / (n-1)` using i64.
3. Bucket index `(x-min)/gap`; maintain `bucket_min[k]`, `bucket_max[k]` initialized sentinel; mark non-empty.
4. Scan non-empty buckets in order: max gap = max(bucket_min[cur] - prev_max); update prev_max = bucket_max[cur].

**Proof:** With n points and n−1 buckets, two values in the same bucket differ by < gap; the maximum adjacent gap must span buckets.

**Rust twist:** `Vec<(i32,i32)>` min/max pairs with `(i32::MAX, i32::MIN)` sentinels or `Option`; bucket index as `usize`; compute `(diff + n as i64 - 2)/(n as i64 -1)`; `i64` differences for overflow safety.

## 6. Order statistics & medians

- **2448 Minimum Cost to Make Array Equal:** weighted median:
  1. Pair `(value, cost)`, sort by value.
  2. Total cost sum `S`; find first value where cumulative cost ≥ `S/2` (weighted median).
  3. Cost = Σ |value - median| * cost (i64).
- **295 Median from Data Stream / 48 Sliding Window Median:** heap/BTreeMap halves (see Data Structures deep dive); median principle: maintain lower half max and upper half min with size balance.
- **215? Kth largest** not present, but **719 K-th Smallest Pair Distance** uses binary search + counting; **4 Median of Two Sorted Arrays** uses partition binary search.
- **Weighted median theory:** minimizing Σ w_i |x - a_i| is a convex piecewise-linear function; derivative zero where weight left/right balanced; any weighted median minimizes. Used in facility location on a line, L1 regression, weighted clustering.

## 7. Coordinate compression & intervals

- Many sweep/range problems compress sorted unique endpoints and use difference arrays/segment trees (`732 My Calendar III`, `218 Skyline`, `715 Range Module`).
- Rust `Vec::dedup` after sorting endpoints; binary search to map value→compressed index (`partition_point`), O(log n) or precompute map `HashMap<i32,usize>`.
- Half-open interval conventions `[l, r)` simplify add/remove: at coordinate r, remove before/after query order matters.

## Rust twists summary

- Types: use `i64` (and `i128` when needed) for products/areas; don't overflow silently in release builds.
- Sorting: `sort_unstable_by` for speed; tuple lexicographic order often encodes tie rules; `dedup` after sort.
- Maps: `HashMap` for slope keys; `BTreeMap` for ordered heights/event states; lazy heap deletion with `Reverse`/max `BinaryHeap`.
- Floating point: avoid when exact comparisons possible (slopes as normalized integer pairs, cross products for geometry, weighted medians with integers); `f64` only for actual averages/24-game with EPS.
- Output shapes: LeetCode geometry outputs sometimes use hull points in a specific order (`Vec<Vec<i32>>`); dedupe endpoints and preserve monotone order.

## C / Python contrasts

- **C:** custom hash tables for slope pairs, manual sorting comparators, careful integer widths (avoid overflow with `long long`), no built-in ordered multiset (implement heap/treap/sorted array); geometry loops straightforward.
- **Python:** tuple sorting/grouping, `math.gcd`, `collections`/`heapq`, big ints eliminate overflow; easier expression of sweep events, but slower loops mean O(n log n) and avoiding redundant work matter; no std sorted map (bisect list or heapq lazy).
- **Rust:** express geometry types safely with structs/arrays; integer overflow panics in debug (good during development) but check release; BTreeMap/Heap/VecDeque cover most needs; `i128` conveniently solves cross-product bounds.

## Checklist

- Geometry: normalized direction, vertical/duplicate points, collinear handling (include/exclude per problem statement), overflow-safe cross products.
- Sweep line: event tie ordering (start before end / remove after query), multiset duplicates, only emit on height change.
- Buckets: correct ceiling width in integer math; bucket count/index bounds.
- Weighted median: total weight crossing threshold; integer cost sum widths.
- Deterministic output ordering when required; dedupe sorted points/endpoints.

## Exercises

1. Run Andrew's monotone chain by hand on `[(1,1),(2,2),(2,0),(2,4),(3,3),(4,2)]` for both collinear-keeping and collinear-discarding rules.
2. Show why normalizing slope sign is required for `(1,1)` vs `(-1,-1)`; what answer would HashMap produce without it?
3. Handle skyline events for buildings `[2,9,10],[3,7,15],[5,12,12],[15,20,10],[19,24,8]` and check event tie ordering at x=9/15.
4. Prove 164's algorithm when all values equal or n=2.
5. Compute weighted median and cost for `[value,cost]` pairs from 2448 sample; compare using `f64` average vs weighted median.
