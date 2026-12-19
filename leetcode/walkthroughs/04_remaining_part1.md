# Walkthroughs 4 — Remaining Problems (Part 1)

Full walkthroughs for 33 more problems. Format: **Idea/invariant · Complexity · Rust twist / alternatives · Self-check.** (Parts 1–3 in `01`–`03` cover the earlier 34; `05_remaining_part2.md` covers the rest.)

---

## 23. Merge k Sorted Lists
**Idea.** Min-heap over current heads of each list. Pop smallest node, append to output, push its successor. Dummy head simplifies stitching.
**Complexity.** `O(N log k)` time, `O(k)` heap.
**Rust twist.** `BinaryHeap` is max-heap: use `BinaryHeap<Reverse<(i32, usize)>>` with indices into a `Vec<Option<Box<ListNode>>>` or values; owning `Box` nodes requires `take()` on `next`. Alternatives: divide-and-conquer pairwise merging O(N log k).
**Self-check.** Empty list array, one list, equal values, memory ownership after merge.

## 25. Reverse Nodes in k-Group
**Idea.** Dummy head; count if k nodes remain; detach block, reverse pointers, reconnect previous tail to reversed head and reversed tail to next block.
**Complexity.** `O(n)` time, `O(1)` extra.
**Rust twist.** With `Option<Box<ListNode>>`, repeatedly `take()` `next` while reversing; use helper returning new head. `&mut` aliasing rules make raw pointer tricks unnecessary.
**Self-check.** n not multiple of k, k=1, k=n, fewer than k nodes.

## 32. Longest Valid Parentheses
**Idea.** Stack of indices; push each `(`; on `)` if stack non-empty pop one and update `max(i - stack.top)`, else push `i` as new base. Seed stack with `-1`.
**Complexity.** `O(n)` time, `O(n)` space (DP variant also O(n)).
**Rust twist.** `Vec<isize>` or `Vec<i32>` for `-1` sentinel; iterate bytes. DP alternative: `dp[i]` length of longest valid ending at `i`.
**Self-check.** `""`, `"(()"`, `")()())"`, nested/concatenated groups.

## 37. Sudoku Solver
**Idea.** Backtracking over empty cells using 9-bit masks for row/col/box; try digits absent from all three, recurse, restore masks.
**Complexity.** Exponential worst-case; pruning/puzzle constraints make it fast.
**Rust twist.** `u16` row/col/box masks and `(mask >> d) & 1`; mutate `&mut [[u8;9];9]`, copy indices before recursion. Could choose most-constrained empty cell for speed.
**Self-check.** Valid puzzle, nearly full board, invalid? (assumes valid), duplicate digit blocking.

## 41. First Missing Positive
**Idea.** Only values `1..=n` matter; cyclically place `nums[i]` at index `nums[i]-1` if destination holds a different valid value. First mismatch gives answer; else `n+1`.
**Complexity.** `O(n)` time, `O(1)` extra.
**Rust twist.** Guard duplicate equal values to avoid infinite swap loop (`nums[i] != nums[dest]`); convert to `usize` after range check; `slice::swap`.
**Self-check.** `[1,2,0]`, `[3,4,-1,1]`, `[7,8,9,11,12]`, duplicates, empty? (n≥1).

## 51. N-Queens
**Idea.** Place one queen per row; track columns and both diagonals as bitmasks; when row==n convert placement to board strings.
**Complexity.** `O(n!)` worst, heavily pruned by bitmasks; output-sensitive.
**Rust twist.** Shifts `cols`, `diag1`, `diag2`; recursion `&mut Vec<usize>` placement; build `String` rows with `'.'`/`'Q'`.
**Self-check.** n=1, n=2/3 (empty), n=4 (2 solutions), board formatting.

## 124. Binary Tree Maximum Path Sum
**Idea.** Post-order DFS: each node returns best downward gain `node.val + max(0,left_gain,right_gain)`; global answer updated with `node.val + max(0,left) + max(0,right)`.
**Complexity.** `O(n)` time, `O(h)` recursion stack.
**Rust twist.** LeetCode nodes are `Option<Rc<RefCell<TreeNode>>>`; clone child handles before recursive calls (don't hold `Ref` across recursion). Use `i32::MIN` initial best and `i64` if bounds demand. Local version can use `Option<Box<Node>>`.
**Self-check.** Single negative node, all negative chain, path through root, left-only chain.

## 126. Word Ladder II
**Idea.** BFS from `begin_word` computes shortest distance to each word using wildcard buckets (`h*t`) or 26-letter mutations. DFS follows only edges with `dist[next] == dist[cur]+1`; collect path when `end` reached.
**Complexity.** `O(V + E + output paths)` time; adjacency building O(total word length × 26).
**Rust twist.** Intern words in `Vec<String>` + `HashMap<String, usize>`; `VecDeque<usize>` BFS; DFS `&mut Vec<usize>` path; beware borrowing maps while mutating distances.
**Self-check.** No path, multiple shortest paths, begin==end (constraints differ), unreachable end not in word list.

## 127. Word Ladder
**Idea.** Unweighted shortest path BFS. From each word mutate each position over `a..z` (or prebuild wildcard pattern buckets); remove found words from unused set to avoid revisits.
**Complexity.** `O(N·L·26)` time; `O(N)` visited.
**Rust twist.** `HashSet<String>` unused + `VecDeque<String>`; reuse a `Vec<u8>` buffer for mutations and restore char, checking `from_utf8` (ASCII okay). Converting candidate to `&str` lets `remove(candidate)` avoid extra allocation.
**Self-check.** `begin == end` (returns 1? problem says end != begin), end not in list → 0, chain of length 2.

## 132. Palindrome Partitioning II
**Idea.** Precompute `pal[i][j]` via length DP. Prefix DP: `dp[i] = min cuts for s[..i]`; for each `j<i` with `pal[j][i-1]`, `dp[i]=min(dp[i], dp[j]+1)`; answer `dp[n]-1` (cuts) or `dp[n]` partitions.
**Complexity.** `O(n²)` time/space.
**Rust twist.** `Vec<Vec<bool>>` for n≤2000 (~4MB) fine; optimize by center expansion generating palindromes and relaxing `dp[r+1] = min(dp[r+1], dp[l]+1)` without table; bytes for checks.
**Self-check.** Single char, `"aab"`, `"abab"`, all same char.

## 140. Word Break II
**Idea.** `solve(start)` returns all sentences for suffix `s[start..]`. Try every `end>start` with `s[start..end]` in dictionary; recurse; prepend word + space. Memoize results per start.
**Complexity.** Output-sensitive; potentially exponential in number of sentences.
**Rust twist.** `HashMap<usize, Vec<String>>` memo; compute recursively then insert (avoid holding `&mut` across recursion); clone returned strings. Alternative: prune with a `can_break: Vec<bool>` suffix DP first.
**Self-check.** No solution → empty vec, duplicates dictionary, word reuse, trailing spaces.

## 154. Find Minimum in Rotated Sorted Array II
**Idea.** Binary search: if `nums[mid] > nums[hi]` min is right (`lo=mid+1`); if `<` min is left (`hi=mid`); if equal, duplicates obscure side → `hi -= 1`.
**Complexity.** O(log n) typical; O(n) worst-case (all equal), unavoidable.
**Rust twist.** `lo + (hi-lo)/2`; only decrement `hi` when `lo<hi`; alternatively find first index where `nums[i] < nums[n-1]`.
**Self-check.** All equal, rotated sorted with duplicates, single element, not rotated.

## 164. Maximum Gap
**Idea.** Pigeonhole: if n<2 return 0; range `diff=max-min`; bucket width `ceil(diff/(n-1))`; track min/max per non-empty bucket; answer max gap between consecutive non-empty bucket min and previous bucket max.
**Complexity.** `O(n)` time, `O(n)` space.
**Rust twist.** `i64` for diff/bucket width/index to avoid overflow; integer ceiling `(diff + n - 2)/(n - 1)`; store `(i32::MAX, i32::MIN)` sentinels or `Option`.
**Self-check.** Two elements, all equal (0), evenly spaced, unsorted.

## 188. Best Time to Buy and Sell Stock IV
**Idea.** DP over prices with arrays `hold[j]` (best balance holding after ≤j transactions) and `cash[j]` (best balance no stock). For each price, update descending `j` from k..1: `cash[j]=max(cash[j], hold[j]+p)`, `hold[j]=max(hold[j], cash[j-1]-p)` using previous day's cash[j-1] if iterating descending.
**Complexity.** `O(nk)` time, `O(k)` space; if k≥n/2 use greedy sum of positive increases.
**Rust twist.** Use `i64` and `i64::MIN/4` sentinel to avoid overflow; descending j is crucial. Consider cap k=min(k,n/2).
**Self-check.** k=0, k large, decreasing prices, single day, k=1 matches Best Time I.

## 233. Number of Digit One
**Idea.** For each decimal place `factor=1,10,...≤n`, decompose `high=n/(factor*10)`, `cur=(n/factor)%10`, `low=n%factor`. Count ones at that place: `high*factor + (cur>1 ? factor : cur==1 ? low+1 : 0)`.
**Complexity.** `O(log₁₀ n)` time, O(1) space.
**Rust twist.** `i64` for factor/`high*factor` to avoid overflow; loop `while factor <= n`; careful n=0 returns 0.
**Self-check.** n=13 → 6, n=0, n=99? n=1000? compare brute for small n.

## 282. Expression Add Operators
**Idea.** Backtracking splits of the digit string into operands (no leading zeros unless single "0"), passing `eval` and `last_term`. `+`: `eval+term`, last=term; `-`: `eval-term`, last=-term; `*`: `eval - last + last*term`, last=last*term. At end if eval==target add expression string.
**Complexity.** Exponential in split points (~`O(4^n)` with 3 ops), pruned output.
**Rust twist.** Parse operand incrementally as `i64` while extending substring (avoid `parse` each time); `i64` values; build expression `String`/`Vec<String>` and join. Watch leading zeros.
**Self-check.** `"123", 6` → `["1+2+3","1*2*3"]`, `"232", 8`, `"00"` handling, single digit target.

## 295. Find Median from Data Stream
**Idea.** Two heaps: lower half max-heap (`low`), upper half min-heap (`high`); keep `low.len()==high.len()` or `low.len()==high.len()+1`. Insert based on `num <= *low.peek()`, rebalance; median = top low or average tops.
**Complexity.** `O(log n)` add, `O(1)` find median, `O(n)` space.
**Rust twist.** `BinaryHeap<i32>` max + `BinaryHeap<Reverse<i32>>` min; careful first insertion (`low` empty); avoid overflow in `(a+b) as f64 / 2.0` by casting before addition.
**Self-check.** Add pattern `[1,2],[3]` etc., negatives, duplicates, even/odd counts.

## 315. Count of Smaller Numbers After Self
**Idea.** Coordinate compress sorted unique values to ranks 1..m. Sweep right to left with Fenwick tree: `ans[i] = query(rank-1)`; `add(rank, 1)`. Fenwick prefix count O(log n).
**Complexity.** `O(n log n)` time, `O(n)` space.
**Rust twist.** 1-indexed BIT `Vec<usize>` or `i32`; lowbit `i & (!i + 1)` or `i & i.wrapping_neg()`; rank via `sorted.binary_search(&x).unwrap()+1`.
**Self-check.** Duplicates (strictly smaller), ascending, descending, single element.

## 321. Create Maximum Number
**Idea.** For every split `k1 + k2 = k` within lengths: extract lexicographically maximum subsequence of length `k1` from nums1 (monotonic decreasing stack: pop while smaller than current and enough remaining) and `k2` from nums2; merge the two results picking lexicographically larger remaining suffix at each step (compare slices, not just current element); keep max result.
**Complexity.** `O(k·(m+n))` for all splits + merges; n,m≤? fine.
**Rust twist.** Helper functions on `&[i32]` returning `Vec<i32>`; lexicographic slice compare (`a > b` compares lexicographically in Rust!) makes merge easy: `if a[i..] > b[j..] { take a } else ...` — slices implement `Ord`. Avoid that if equal suffix lengths differ? `>` handles.
**Self-check.** k larger than one array, zeros, equal digits, all splits valid, result starts with zeros? (LeetCode allows leading zeros in array digits).

## 327. Count of Range Sum
**Idea.** Prefix sums `P[0..=n]` as `i64`; count pairs `i<j` with `lower <= P[j]-P[i] <= upper` using modified merge sort: during cross merge count with two monotone pointers `lo,hi` over sorted left half for each right value: count `P[i] <= P[j]-lower` minus `P[i] < P[j]-upper`, then merge halves.
**Complexity.** `O(n log n)` time, `O(n)` space.
**Rust twist.** Prefix sums can exceed i32; use `Vec<i64>` + temp buffer; careful boundary arithmetic and inclusive ranges; avoid recomputing counts in merge step incorrectly.
**Self-check.** Single element, negative numbers, lower/upper wide range, sample `[0,0]` etc.

## 332. Reconstruct Itinerary
**Idea.** Directed multigraph; find Eulerian trail from `"JFK"` using Hierholzer: DFS consuming smallest lexical edge, append airport on postorder; reverse result. Sort adjacency descending and `pop()` gives lexical smallest; or use min-heap per airport.
**Complexity.** `O(E log E)` sort + `O(E)` traversal.
**Rust twist.** `HashMap<String, Vec<String>>`; sort reverse (`sort_unstable_by(|a,b| b.cmp(a))`), pop; borrow checker: remove/obtain next destination before recursive DFS to avoid double mutable borrow; iterative stack variant avoids recursion depth and borrow friction.
**Self-check.** Multiple tickets same route, dead-end branch that must be visited after, lexical tie-breaking, one ticket.

## 336. Palindrome Pairs
**Idea.** Map each word's reverse to index (list if duplicates). For each word split at positions `0..=len`: if prefix palindrome and reverse(suffix) exists → pair `(idx, j)`; if suffix palindrome and reverse(prefix) exists → pair `(j, idx)`; skip pairing with self; handle empty string carefully to avoid duplicates.
**Complexity.** `O(total_chars²)` naive palindrome checks + slicing; Hash map lookup O(total chars).
**Rust twist.** `HashMap<String, usize>`; check followed by insert; byte slices for palindrome check; `i != j`; dedupe result pairs or construct conditions to avoid duplicates. Slices allocate when using `&str` indexing; fine.
**Self-check.** `["abcd","dcba","lls","s","sssll"]`, empty words `[""]`, duplicates.

## 352. Data Stream as Disjoint Intervals
**Idea.** Maintain `BTreeMap<start, end>` of disjoint intervals. `add(v)`: find predecessor interval (`range(..=v).next_back`) and successor (`range(v..).next`); merge any containing/adjacent intervals around `v` into one new interval; remove merged keys; insert merged interval.
**Complexity.** `O(log n)` per add (plus merges amortized), `O(n)` output.
**Rust twist.** `BTreeMap::range`, collect keys to remove before mutating; handle predecessor endpoint ≥ v or v+1, successor start ≤ v+1; `get_intervals` collects pairs in order.
**Self-check.** duplicate v, adjacent v-1/v+1, bridging two intervals, empty map, large gaps.

## 354. Russian Doll Envelopes
**Idea.** Sort by width ascending; for equal widths sort height **descending** (so same-width can't chain). Then answer is length of strictly increasing subsequence of heights (patience sorting with `tails` and lower_bound).
**Complexity.** `O(n log n)` time, `O(n)` space.
**Rust twist.** `sort_by(|a,b| a[0].cmp(&b[0]).then(b[1].cmp(&a[1])))`; `tails` with `partition_point(|&x| x < h)` (lower_bound for strict LIS) then replace/append. `Vec<i32>` heights.
**Self-check.** Same width pairs, duplicate sizes, already decreasing, single envelope.

## 403. Frog Jump
**Idea.** State `(stone_index, last_jump)`; maintain `Vec<HashSet<i32>>` or `HashMap<usize,HashSet<i32>>` of jumps reaching stone i. Start at stone 0 with jump 0 (or set stone 1 with jump 1); from `(i,k)` try `k-1,k,k+1` positive jumps landing on existing stones; return true if last stone reachable.
**Complexity.** `O(n * max_jumps)` states; n≤2000; jumps bounded by sqrt? In practice O(n²).
**Rust twist.** Positions sorted; use `HashMap<i32, usize>` position→index for O(1) landing lookup; `HashSet<i32>` per stone; BFS/DFS iterative to avoid recursion. Dedup duplicate positions not present.
**Self-check.** Stone 1 jump; no path; large gaps; single/two stones.

## 407. Trapping Rain Water II
**Idea.** Flood from boundary inward with min-heap of heights. Push all border cells with their heights, mark visited; pop lowest cell `(h,r,c)`; each unvisited neighbor: water added = `max(0, h - nh)`; push neighbor with effective height `max(h, nh)` (new boundary).
**Complexity.** `O(mn log(mn))` time, `O(mn)` space.
**Rust twist.** `BinaryHeap<Reverse<(i32, usize, usize)>>`; flatten indices optional; `Vec<Vec<bool>>` visited; boundary duplicates avoided by marking on push. Heights sum `i64`? LeetCode per-cell bound maybe sums up to 2e9; use i64 accumulator.
**Self-check.** Flat grid, bowl shape, empty/single cell, border-only heights.

## 432. All O`one Data Structure
**Idea.** Track `key→count`; bucket sets keyed by count in an ordered structure. `inc`: move key from bucket c to c+1 (create/remove buckets). `dec`: move from c to c-1; if c==1 remove key. `getMaxKey/getMinKey`: any key in max/min count bucket.
**Complexity.** O(1) with ordered bucket linked list (counts differ by 1); Rust implementation can use `BTreeMap<usize, HashSet<String>>` giving O(log distinct) per op, accepted.
**Rust twist.** `HashMap<String, usize>` + `BTreeMap<usize, HashSet<String>>`; `first_key_value`/`last_key_value`; remove empty bucket sets; `entry` API. Strict O(1) extension: arena doubly linked buckets.
**Self-check.** inc/dec new keys, dec to zero removes, getMax/getMin on empty, duplicates/keys.

## 440. K-th Smallest in Lexicographical Order
**Idea.** Treat numbers 1..n as trie prefixes: `count_steps(cur, n)` counts nodes in subtree from `cur` to `next=cur+1` by walking `cur*=10, next*=10` until >n. Start `cur=1`, k (1-indexed). While k>1: `steps=count(cur,n)`; if steps>=k descend `cur*=10`; else `k-=steps; cur+=1`. Stop when cur>n.
**Complexity.** O((log n)²) roughly (digits × traversal); O(1) space.
**Rust twist.** `i64`/`u64` for `cur*10` overflow safety; implement `steps` loop with `first<=n`, accumulate `min(n+1,next)-first`; avoid returning extra when cur>n.
**Self-check.** n=13 k values, k=n, n large, single digit.

## 472. Concatenated Words
**Idea.** Sort words by length. Query each word against trie of previously inserted shorter words: `can_split` via DFS/DP where each trie terminal ends a word and requires ≥2 words total; if not splittable (or single-piece), insert afterwards. Return compounds.
**Complexity.** O(total chars + trie traversals per word worst O(L²)); memoize failed positions within word.
**Rust twist.** Arena trie with `HashMap<u8,usize>` or `[Option<usize>;26]`; query before insert avoids using word itself; DP `Vec<bool>` splitting positions; borrow trie immutably then mutate after query (separate scopes).
**Self-check.** `"cat","cats","catsdogcats","dog","dogcatsdog","hippopotamuses","rat","ratcatdogcat"`; no compounds; single char words.

## 480. Sliding Window Median
**Idea.** Maintain lower half and upper half as ordered multisets (`BTreeMap<i32, usize>` counts). Balance sizes: `small` holds `(k+1)/2` smallest, `large` rest. Insert/remove window value, rebalance by moving `last_key_value` of small or `first_key_value` of large; median = max small (`k` odd) or average of max small/min large.
**Complexity.** `O(n log k)` time, `O(k)` space.
**Rust twist.** `BTreeMap::first_key_value`/`last_key_value`; helper decrement/remove zero counts; avoid `BTreeSet` because duplicates; computation median in f64.
**Self-check.** k=1, k=n, even/odd k, duplicates, negative numbers.

## 493. Reverse Pairs
**Idea.** Merge sort: count pairs `i<j` with `nums[i] > 2*nums[j]` across halves before merging them. For each right `j` (ascending), advance pointer `i` in left while `nums[i] <= 2*nums[j]`; add `mid - i`; both halves sorted so pointer monotonic. Then merge halves.
**Complexity.** `O(n log n)` time, `O(n)` temp space.
**Rust twist.** Cast to `i64` before multiplying `2 * nums[j]` to avoid overflow (UB in C, panic/wrap in Rust debug/release); merge into auxiliary buffer; slices vs indices.
**Self-check.** All equal (0), sorted (0), reverse pairs count small brute, extreme INT values.

## 552. Student Attendance Record II
**Idea.** State `(a_count ∈{0,1}, trailing_l ∈{0,1,2})` 6 states. Per day add P (reset L, same A), L (if L<2), A (if A==0). Sum states after n days modulo 1e9+7.
**Complexity.** `O(n)` time, O(1) state (or matrix exponentiation O(log n)).
**Rust twist.** `[i64;6]` transitions, reduce mod each day; transitions can be written manually. Matrix exponentiation extension for huge n.
**Self-check.** n=1→3, n=2→8, n=0=1, modulo negatives none.

## 564. Find the Closest Palindrome
**Idea.** For length L, candidates are formed by mirroring prefix; also prefix ±1 mirrored and boundary candidates `10^L+1`, `10^(L-1)-1` (for "999"/"1001"). Exclude original n; choose smallest absolute difference, tie smaller value.
**Complexity.** O(L) per candidate, O(1) candidates.
**Rust twist.** `n` up to 1e18: use `i128` for numeric differences/candidates (or string arithmetic) to avoid overflow; parse prefix, mirror string, parse `i128`; skip >i64 bounds; output string.
**Self-check.** 1→0, 10→9, 11→9 (tie? 9 vs 22: 9 diff 2, 22 diff 11), 99→101, 999→1001, 1000→999, 1234.

---

*Next: [`05_remaining_part2.md`](05_remaining_part2.md).*
