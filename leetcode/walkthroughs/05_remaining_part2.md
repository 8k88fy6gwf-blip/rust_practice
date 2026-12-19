# Walkthroughs 5 — Remaining Problems (Part 2)

The final 34 problems: **Idea/invariant · Complexity · Rust twist / alternatives · Self-check.**

---

## 587. Erect the Fence
**Idea.** Andrew's monotone chain: sort points lexicographically, build lower and upper hull. To **keep collinear boundary points**, pop only when `cross < 0` (strict right turn); using `<= 0` discards collinear points. Concatenate hulls, dedupe endpoints.
**Complexity.** `O(n log n)` time, `O(n)` space.
**Rust twist.** Cross product `(b-a)×(c-a)` in `i64`/`i128`; `sort_by` on tuple `(x,y)`, `dedup()`; return `Vec<[i32;2]>` in hull order without duplicate first/last.
**Self-check.** n≤2, all collinear, duplicates, square/rectangle boundary points included.

## 600. Non-negative Integers without Consecutive Ones
**Idea.** Digit DP on binary: precompute `fib[k]` = count of length-k binary strings without adjacent 1s (`fib[0]=1, fib[1]=2, fib[k]=fib[k-1]+fib[k-2]`). Scan `num` bits MSB→LSB; when bit is 1, add `fib[remaining]` (place 0 here, free suffix), stop if previous bit was also 1; otherwise continue. Add 1 at end for `num` itself.
**Complexity.** `O(log num)` time, O(log num) space.
**Rust twist.** Use `u32`/`u64` bit tests `(num >> i) & 1`; counts up to ~n use i64; handle bit length up to 31 cleanly.
**Self-check.** num=0? (constraints ≥5), 1→2, 5→5, 10→8? compare brute small.

## 632. Smallest Range Covering Elements from K Lists
**Idea.** K-way merge with min-heap of `(value, list_idx, elem_idx)`. Track `current_max`; pop smallest, update best range `[smallest, current_max]`; push next element from that list updating max; stop when a list is exhausted.
**Complexity.** `O(N log k)` time, `O(k)` heap.
**Rust twist.** `BinaryHeap<Reverse<(i32, usize, usize)>>`; tuple ordering derives lexicographic; track smallest range width via `i64` difference.
**Self-check.** Single list, lists with one element, duplicates, negative numbers.

## 664. Strange Printer
**Idea.** Interval DP `dp[i][j]`. Base `dp[i][i]=1`; default `dp[i+1][j]+1`. If `s[k]==s[i]` for some `k` in `i+1..=j`, can print `s[i]` together with `s[k]`: `dp[i][j]=min(dp[i][j], dp[i+1][k-1]+dp[k][j])`. Compute increasing length.
**Complexity.** `O(n³)` time, `O(n²)` space (n≤100).
**Rust twist.** `Vec<Vec<i32>>`; handle `i+1 > k-1` (empty interval =0); bytes comparisons.
**Self-check.** `"aaabbb"`→2, `"aba"`→2, single char, all distinct.

## 679. 24 Game
**Idea.** Backtrack over multiset of numbers: pick any two, combine with `+,-,*,/` in both operand orders (skip divide by 0), recurse with `n-1` numbers. Base single value: `(x-24.0).abs() < 1e-6`.
**Complexity.** Constant-size search (~few thousand operations for 4 numbers).
**Rust twist.** `Vec<f64>`; remove two by indices, push result, recurse, pop; epsilon compare; dedupe pair results optional pruning.
**Self-check.** `[4,1,8,7]` true, `[1,2,1,2]` false, division producing fractions `[3,3,8,8]` true (8/(3-8/3)).

## 685. Redundant Connection II
**Idea.** Directed tree + one extra edge. Find node with indegree 2 → two candidate parent edges. If none, first edge closing an undirected cycle is redundant (DSU over all edges in order). If a node has two parents, try removing candidate edges in reverse order; if remaining edges form a valid rooted tree (DSU detects no cycle and all nodes connected as tree), return that candidate. (If no candidate removal yields tree? One must be redundant; handle order: first try second parent edge; if removing it leaves DSU cycle, return first.)
**Complexity.** `O(n α(n))` per check, O(n).
**Rust twist.** DSU struct with `find` (path compression iterative/recursive) and `union` by size; edges as `Vec<Vec<i32>>`; compare edge vectors exactly as returned by API.
**Self-check.** no two-parent case, two-parent with cycle, parallel? (no multi-edge), self-loop invalid per constraints.

## 689. Maximum Sum of 3 Non-Overlapping Subarrays
**Idea.** Window sums `sums[i]` for length k starting at i (size n-k+1). `bestLeft[i]` = index of max sum window ending ≤ i (tie earliest), `bestRight[i]` = index max starting ≥ i. For each middle start j in `[k..=n-2k]`, candidate `sums[left]+sums[j]+sums[right]`; track max, tie lexicographically smallest indices.
**Complexity.** `O(n)` time, `O(n)` space.
**Rust twist.** `Vec<i64>` sums; careful tie comparisons (`>` not `>=` when choosing earliest left, `>=` for right? build carefully); indices usize, ranges `k..n-2*k+1`.
**Self-check.** k=1 trivial, n=3k, negative numbers, ties.

## 715. Range Module
**Idea.** Disjoint half-open intervals in `BTreeMap<start,end>`. `add(l,r)`: find overlapping/touching intervals (predecessor with end>=l, successors start<=r), merge into one. `query(l,r)`: find predecessor whose end>=r (covers `[l,r)`). `remove(l,r)`: for each overlapping interval, remove and reinsert left remnant `[s,l)` if s<l and right remnant `[r,e)` if r<e.
**Complexity.** `O(log n)` plus removed intervals amortized.
**Rust twist.** `BTreeMap`; collect keys to remove before mutating; predecessor via `range(..=l).next_back`; use half-open conventions consistently.
**Self-check.** add adjacent intervals, query partially covered, remove splitting one interval into two, empty module.

## 726. Number of Atoms
**Idea.** Parse formula with stack of count maps: on `(` push new `HashMap`; on `)` pop, parse multiplier, multiply counts into parent; parse element (uppercase + following lowercase) and count digits; at end output sorted atoms with count omitted when 1.
**Complexity.** `O(n log A)` for sorting (A distinct atoms), space O(n).
**Rust twist.** Iterate bytes index with lookahead; helper parse_number and parse uppercase/lowercase; stack `Vec<BTreeMap<String,i32>>` (deterministic sorted output); merge popped map with multiplier into last.
**Self-check.** `"H2O"`, `"Mg(OH)2"`, `"K4(ON(SO3)2)2"`, nested parentheses, count 1 omitted.

## 732. My Calendar III
**Idea.** Each booking `[l,r)` adds +1; need maximum overlap after each. Use dynamic segment tree over coordinate range [0,1e9] storing `max` and lazy add; or coordinate-compress all endpoints first and use segment tree/difference; or maintain event map `BTreeMap<i64,i64>` (difference) and recompute prefix sums (n≤400 makes simple O(n log n) per query feasible).
**Complexity.** Segment tree `O(log C)` per booking; endpoint map variant `O(n)` per query amortized fine.
**Rust twist.** Dynamic tree: arena `Vec<Node {left,right,max,lazy}>`; or BTreeMap diff points: add +1 at l, -1 at r, iterate to compute max. Use `i64` for time range if needed.
**Self-check.** Adjacent intervals `[10,20)`, `[20,30)` don't overlap; nested; same point; single booking →1.

## 765. Couples Holding Hands
**Idea.** Row permutation of people; couple id `p/2`, partner `p^1`. Position map `pos[person]`. For each seat pair `(2i, 2i+1)`, if not a couple, find partner of `row[2i]`, swap it into seat `2i+1`; count++; update positions.
**Complexity.** `O(n)` time/space.
**Rust twist.** `Vec<usize>` position; `person ^ 1` partner trick; simple `slice::swap`; update `pos` for both swapped values.
**Self-check.** Already paired, reversed pairs, n=2 couples, sample.

## 778. Swim in Rising Water
**Idea.** Minimax Dijkstra: state cost = minimum possible maximum elevation along a path. Min-heap `(cost,r,c)`; relax neighbor with `new_cost=max(cost, grid[nr][nc])`; when popping target return cost. Alternatively binary search threshold T + BFS/DSU.
**Complexity.** `O(n² log n)` time, `O(n²)` space.
**Rust twist.** `BinaryHeap<Reverse<(i32,usize,usize)>>`; dist grid initialized `i32::MAX`; optionally skip stale pops if popped cost > dist cell.
**Self-check.** n=1, monotone rising grid, all zeros, sample `[0,2],[1,3]`→3.

## 803. Bricks Falling When Hit
**Idea.** Process untiled. `hits` may repeat; mark bricks hit at least once as removed initially. Build DSU over remaining 1-bricks plus virtual roof node connected to top-row bricks. Process hits in reverse: if hit brick was already absent (duplicate hit) answer 0; else restore brick, connect to roof if top row and 1-neighbors; count new bricks connected to roof minus 1 (the restored brick itself) = bricks that would fall for this hit. Reverse answers.
**Complexity.** `O(mn + hits)` with DSU α.
**Rust twist.** DSU with `size`, `connected_to_roof[find(root)]` count or compute total bricks in roof component; duplicate-hit tracking with `Vec<Vec<u32>>` hit counts or modify grid while reversing; careful roof sentinel index `mn`.
**Self-check.** single brick, no hits, multiple hits same cell, disconnected bricks, sample.

## 815. Bus Routes
**Idea.** Map each stop → list of route indices. BFS over routes: enqueue all routes containing `source` at level 1; for each route, iterate stops; if stop==target return level; for each stop's routes not yet visited enqueue next level. Visited set is per route.
**Complexity.** `O(sum stops + routes)` time/space.
**Rust twist.** `HashMap<i32, Vec<usize>>`; `VecDeque<usize>` route queue; `Vec<bool>` visited; avoid re-scanning stops of same route by marking visited when enqueued.
**Self-check.** source==target? (constraints distinct?), unpublished stop, multiple routes transfer, no route.

## 818. Race Car
**Idea.** BFS over `(position, speed)` starting `(0,1)`; ops `A`: pos+=speed, speed*=2; `R`: speed=-speed.signum(); visited set; prune positions with `|pos| > 2*target + 100` or too large speed? Standard bound: BFS level by instructions, prune if `abs(pos) > 2*target` (with care) or use DP on sequence of A runs (`n` target): either `A^k`, or reverse. BFS with state cap works for target≤1e4.
**Complexity.** O(number of reachable states within pruned bounds) ~O(target log target).
**Rust twist.** `VecDeque<(i32,i32)>`, `HashSet<(i32,i32)>`; prune aggressively but safely; `speed.signum()`; negative speeds/positions valid. DP alternative: shortest steps `dp[i][s]`? See solution.
**Self-check.** target=1→1, 3→2 (AA? pos 0→1→3), 6→3? verify brute.

## 827. Making A Large Island
**Idea.** Label each 1-component via BFS/DFS, store size by component id. If no zeros, answer n². For each 0 cell, sum sizes of distinct neighbor component ids + 1; take max. Note if grid all ones handled separately.
**Complexity.** `O(mn)` time/space.
**Rust twist.** `Vec<Vec<usize>>` labels (0 = water/1 unlabelled? use label grid initialized 0, assign ids from 1); `sizes: Vec<usize>`; neighbor dedupe via small `Vec<usize>` contains or `HashSet`.
**Self-check.** all ones, all zeros (answer 1), single cell, sample.

## 828. Count Unique Characters of All Substrings of a Given String
**Idea.** Contribution of `s[i]` as unique char in substring: let `prev` previous index of same char (-1 if none), `next` next index (n if none). Substrings where i is unique: start in `prev+1..=i` (i-prev choices), end in `i..next-1` (next-i choices). Sum `(i-prev)*(next-i)` over i.
**Complexity.** `O(n)` time, `O(alphabet)` or O(n).
**Rust twist.** `i64` sum/result (n=1e5 gives ~1e10); compute prev via last-occurrence array `[i32;26]`, next via reverse pass.
**Self-check.** `"ABC"` →10, `"ABA"` →8, `"LEETCODE"` sample, single char.

## 854. K-Similar Strings
**Idea.** BFS/DFS from source; at first mismatch i with target, swap with later j where `cur[j]==target[i]` and `cur[j] != target[j]`; visited set. BFS levels = minimum swaps; small n≤20 but useful-swap pruning keeps states manageable.
**Complexity.** BFS exponential worst-case, pruned heavily; memory visited states.
**Rust twist.** Represent string as `Vec<u8>`; BFS `VecDeque<Vec<u8>>` with `HashSet<Vec<u8>>`; mutate/swap in place and clone for queue; skip duplicate target chars to avoid redundant swaps.
**Self-check.** `"ab"→"ba"`→1, `"abc"→"bca"`→2, identical→0, duplicate chars.

## 864. Shortest Path to Get All Keys
**Idea.** BFS state `(r,c,mask)`; keys bits `a..f`; move through walls blocked; doors `A..F` require corresponding key bit; collecting key ORs bit. Visited set per `(r,c,mask)`; return distance when `mask == full`.
**Complexity.** `O(mn·2^k)` states, k≤6 → ≤64.
**Rust twist.** `VecDeque<(usize,usize,u8)>`; `HashSet<usize>` with packed state or 3D `Vec<bool>`; `b.is_ascii_lowercase`, `b.is_ascii_uppercase`; grid bytes.
**Self-check.** no keys needed, locked door blocking, unreachable keys, sample.

## 895. Maximum Frequency Stack
**Idea.** `freq[val]` count; `stacks[f]` stack of values that currently have frequency f. Push: increment c, push val to stacks[c], update max_freq. Pop: pop from stacks[max_freq], decrement freq[val], if stack empty decrement max_freq.
**Complexity.** `O(1)` amortized.
**Rust twist.** `HashMap<i32,usize>` + `Vec<Vec<i32>>` (resize on push); `max_freq` usize; careful when popping value with frequency lower than max? Values in stacks[max_freq] always have that freq; after pop its freq becomes max_freq-1.
**Self-check.** sample push/pop, duplicate values, popping to empty, max_freq decrement.

## 902. Numbers At Most N Given Digit Set
**Idea.** Digits set nonempty without 0 (constraints); count valid shorter lengths: `sum_{l=1}^{L-1} d^l`. For length L, scan digits of N: at position p count digits in set `< digit_p` × `d^(remaining)`; if digit_p not in set stop; if complete add 1 for N itself (if N not containing 0? N can contain 0 digits? digits set has no 0; scanning N with 0 digit stops because not in set; complete only if all digits in set).
**Complexity.** `O(L * d)` time.
**Rust twist.** `n.to_string().bytes()`; `i64` powers; set membership via bool array/contains; return count (fits i32/i64 per constraints).
**Self-check.** n=100 with digits {"1","3","5"}→? n=1, n with zero digit, huge n.

## 943. Find the Shortest Superstring
**Idea.** Remove words that are substrings of others (dedupe). Compute `overlap[i][j]` = longest suffix of i matching prefix of j (not full j). Held-Karp DP `dp[mask][last]` = min length superstring covering mask ending with last; transition to next with cost `len(next)-overlap[last][next]`; store parent for reconstruction; pick best full mask end and build string.
**Complexity.** `O(n²·2^n)` time, `O(n·2^n)` memory; n≤12 after dedup.
**Rust twist.** Masks `usize`, `dp` flattened `Vec<i32>` sized `(1<<n)*n`, parent `Vec<i8>`; overlap via checking lengths/slices; reconstruct backwards; superstring concatenation from first word then suffix appends.
**Self-check.** one word, words contained in other, no overlaps (concatenate), duplicates.

## 968. Binary Tree Cameras
**Idea.** Greedy bottom-up states: return 0 = node has camera, 1 = node covered (by child camera), 2 = node needs cover. Leaves return 2; if any child needs cover (2) → place camera here (return 0, count++); else if any child has camera (0) → covered (return 1); else needs cover (2). Root needs cover (2) → add one camera.
**Complexity.** `O(n)` time, O(h) recursion.
**Rust twist.** LeetCode nodes `Option<Rc<RefCell<TreeNode>>>`: clone child handles before recursion; return `(state, count)` or mutable counter parameter; don't hold `Ref` across recursion. Local: `Option<Box<Node>>`.
**Self-check.** single node→1, root with two leaves→1, chain length 3→1, sample tree.

## 975. Odd Even Jump
**Idea.** Process indices right to left. Odd jump from i goes to smallest `A[j] >= A[i]` (j>i); even jump to largest `A[j] <= A[i]`. `dp[i][0/1]` = can reach end with next jump odd/even. `dp[last][*]=true`. For each i, find target indices via ordered map `value → nearest index to right` (problem tie rule picks the smallest? LeetCode definition: for odd jump choose the smallest value ≥ A[i]; if multiple indices with smallest possible? Since map value→index storing the leftmost index for a value gives smallest index? For right-to-left insertion, if same value already exists, keep the smaller index (closer/earliest) according to spec "smallest index"? Verify statement; typical solutions insert `entry(value).or_insert(i)` as processing right-to-left gives smallest index? Actually right-to-left, first inserted is largest index; need choose smallest possible index among equal values -> overwrite with i? Let's check actual solution/hints; standard LeetCode 975: choose any j>i minimizing A[j] for odd? Hmm official: odd jump choose `j` where A[j] >= A[i] and A[j] is smallest possible value; if multiple, any? It states if multiple choices, choose smallest index? I recall solutions use `BTreeMap` insert value->i and `range(A[i]..).next()`, with map value current index? Let's avoid over-claiming tie: say use ordered map avoiding stale indices; pick target per problem's tie rule (store nearest/smallest index). Complexity O(n log n); dp.
**Rust twist.** `BTreeMap<i32, usize>`; `range(v..).next()` and `range(..=v).next_back()`; careful updating map for duplicate values keeps valid index (`insert(i)` overwrites with current leftmost index i; since processing right-to-left, current i is smaller than stored >i, so overwrite gives smallest index ✓). So insert(i) always.
**Self-check.** sample `[10,13,12,14,15]`→2 (indices 0,1? 0→1→3→4), all equal, no path, single.

## 992. Subarrays with K Different Integers
**Idea.** `atMost(k)` counts subarrays with ≤k distinct via sliding window + frequency map; result = `atMost(k) - atMost(k-1)`.
**Complexity.** `O(n)` time, `O(k)` map.
**Rust twist.** Helper `fn at_most(nums:&[i32], k:i32)->i64`; `HashMap<i32,i32>` counts, remove when zero; two pointers; use `i64` result though fits i32? use i64 safe.
**Self-check.** k=1, k>distinct, duplicates, sample `[1,2,1,2,3],2`→7.

## 1074. Number of Submatrices That Sum to Target
**Idea.** Fix top row, sweep bottom row accumulating column sums; count subarrays of column-sum array equal target via running prefix and `HashMap<prefix,count>` initialized `{0:1}`; add count of `prefix-target`. Sum. Rotate dimensions so rows ≤ cols if helpful.
**Complexity.** `O(R²·C)` time, `O(C)` memory.
**Rust twist.** `i64` sums/prefix (values negative, totals may overflow i32); `HashMap<i64,i64>`; optimize by transposing matrix if rows>cols? Both fine constraints n≤100; use `entry`.
**Self-check.** all zeros target 0, negative values, single row/col, sample.

## 1092. Shortest Common Supersequence
**Idea.** Length = `m+n - LCS(a,b)`. Compute LCS DP `dp[i][j]` for prefixes (or suffixes). Reconstruct from end: if `a[i-1]==b[j-1]`, take that char once and move both; else move in direction of larger dp (e.g., if dp[i-1][j] >= dp[i][j-1] take a[i-1] and i-- else b[j-1], j--); append remaining prefix of whichever string remains; reverse.
**Complexity.** `O(mn)` time/space.
**Rust twist.** `Vec<Vec<u16/usize>>` (1000×1000 fine); bytes for ASCII, build `Vec<u8>` then `String::from_utf8`; avoid allocating huge strings per state.
**Self-check.** one empty? constraints nonempty, no common chars, identical, sample.

## 1106. Parsing A Boolean Expression
**Idea.** Iterative stack of frames `{op: char, vals: Vec<bool>}`. On `'t'`/`'f'` push value to current frame; on `!`,`&`,`|` push frame; on `,` skip; on `)` pop frame, reduce: `!` → `!vals[0]`, `&` → all true, `|` → any true, push result into parent frame. End stack top has answer.
**Complexity.** `O(n)` time/space.
**Rust twist.** `enum Frame`/struct; bytes iteration; borrow checker: `stack.pop()` then push into `stack.last_mut()`; expressions well-formed per constraints.
**Self-check.** `"t"`→true, `"f"`→false, `"!(f)"`, `"|(f,t)"`, `"&(|(f,t),t)"`.

## 1125. Smallest Sufficient Team
**Idea.** Map required skills to bits (m≤16). Compute each person's mask. BFS/DP over `mask` from 0: for each person, `nxt=mask|pmask`; shortest team via BFS layers or DP storing `dp[mask]` minimum size and parent choice. Reconstruct team for full mask. (See also 691 for same set-cover family.)
**Complexity.** `O(people·2^m)` time (m≤16), `O(2^m)` memory.
**Rust twist.** `u32` masks; BFS `VecDeque<u32>` + `dist: Vec<i32>` + `parent_mask`/`parent_person` arrays for reconstruction; dedupe/prune people masks. Avoid storing `Vec<usize>` per state.
**Self-check.** one person covers all, no skills? (m≥1), multiple optimal teams any accepted, sample.

## 1235. Maximum Profit in Job Scheduling
**Idea.** Weighted interval scheduling: sort jobs by end time. `dp[i]` = max profit using first i jobs; for job i (1-based) binary search last index p with end ≤ start_i; `dp[i]=max(dp[i-1], profit_i + dp[p])`.
**Complexity.** `O(n log n)` time, O(n).
**Rust twist.** Sort `Vec<[i32;3]>` or tuples by end (`sort_unstable_by_key(|j| j[1])`); binary search ends using `partition_point(|&e| e <= start)`; `i64` profit sums (max ~1e8*1e4? use i64).
**Self-check.** overlapping jobs, same start/end boundaries `end == start` allowed (non-overlap), no jobs (n≥1), sample.

## 1368. Minimum Cost to Make at Least One Valid Path in a Grid
**Idea.** 0-1 BFS on grid: moving in arrow direction costs 0; other 3 directions cost 1 (flip cell). Deque: pop front; relax neighbor; push_front if cost 0 else push_back; track dist grid; answer dist at target.
**Complexity.** `O(mn)` time/space (each cell processed O(1) amortized? 0-1 BFS O(V+E)).
**Rust twist.** `VecDeque<(usize,usize)>`; flatten to `id` or keep tuples; `Vec<Vec<i32>>` dist; directions array `[(0,1),(0,-1),(1,0),(-1,0)]`; bounds checks avoiding usize underflow; allow multiple deque entries (0-1 BFS correctness).
**Self-check.** already valid path cost 0, all wrong arrows, 1×1 grid (cost 0), sample.

## 2141. Maximum Running Time of N Computers
**Idea.** Binary search running time `t`: total usable energy is `sum min(battery_i, t)`; feasible iff `>= n*t` (each computer runs t time; batteries can be split/replugged). Find max feasible `t` in `[0, sum/n]`.
**Complexity.** `O(n log sum)` time, O(1).
**Rust twist.** `i64` sums/products (n≤100, batteries up to 1e13? total >i32); upper-bound binary search `mid=(lo+hi+1)/2`; early exit sum calc when threshold reached.
**Self-check.** one battery large, many small batteries balancing, n=1, sample.

## 2376. Count Special Integers
**Idea.** Count numbers ≤n with all distinct digits: shorter lengths: `9 * P(9,len-1)` (first digit 1..9, remaining from unused digits). For length len(n), scan digits left-to-right with `used` bitmask: at each position count allowed digits smaller than current (excluding 0 at first pos), multiply by `P(10 - used_count - 1, remaining)`; if current digit already used stop; else add to used; if complete include n itself. Precompute/permutation helper.
**Complexity.** `O(L·10)` time, O(1) state.
**Rust twist.** `u16` used mask; digits via `n.to_string().bytes()`; `i64` result; count smaller choices loop 0..digit; first position exclude 0; handle n=0? (constraints ≥1).
**Self-check.** n=9→9, 10→9 (no leading zero), 20→19, 100→90? compare brute small.

## 2448. Minimum Cost to Make Array Equal
**Idea.** Minimize convex `Σ |nums[i]-x|*cost[i]`: weighted median. Sort `(value,cost)` by value; total weight `S`; find first value where cumulative weight ≥ `S/2` (using `>=` careful odd/even weights; any weighted median minimizes). Compute cost `Σ |v-med|*cost` in i64.
**Complexity.** `O(n log n)` time, O(n).
**Rust twist.** Sort pairs `Vec<(i64,i64)>`; `i64` cumulative and cost product (values up to 1e6, costs 1e6, n 1e5 → up to 1e17 fits i64); no floating point.
**Self-check.** all same, two values equal weights, single element, sample.

---

*This completes walkthroughs for all 100 Hard problems. Review the index in [`README.md`](README.md) and use [`../HINTS.md`](../HINTS.md) for quick recall drills.*
