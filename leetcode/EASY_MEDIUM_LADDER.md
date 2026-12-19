# Easy → Medium Topic Ladder

The 100 files in `src/` are all **Hard**. For interview preparation, work through this ladder first/in parallel: it builds the patterns and reflexes that Hard problems assume. Tick boxes as you solve; re-solve anything you needed hints for after 7 days.

Legend: `[ ]` todo, `[x]` solved without hints, `[~]` solved with hints/revisit. Fill confidence 1–5 in `PROGRESS_TRACKER.md`.

## 1. Arrays, Hashing, Two Pointers (≈30)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 1 | Two Sum | Easy | Hash map complement |
| [ ] | 26 | Remove Duplicates from Sorted Array | Easy | Two pointers in-place |
| [ ] | 27 | Remove Element | Easy | Two pointers in-place |
| [ ] | 88 | Merge Sorted Array | Easy | Two pointers from end |
| [ ] | 121 | Best Time to Buy and Sell Stock | Easy | Running minimum |
| [ ] | 122 | Best Time to Buy and Sell Stock II | Medium | Greedy on increases |
| [ ] | 136 | Single Number | Easy | XOR |
| [ ] | 169 | Majority Element | Easy | Boyer–Moore / hash |
| [ ] | 217 | Contains Duplicate | Easy | Hash set |
| [ ] | 219 | Contains Duplicate II | Easy | Hash map with last index |
| [ ] | 242 | Valid Anagram | Easy | Frequency count |
| [ ] | 283 | Move Zeroes | Easy | Two pointers/partition |
| [ ] | 11 | Container With Most Water | Medium | Two pointers + greedy proof |
| [ ] | 15 | 3Sum | Medium | Sort + two pointers + dedupe |
| [ ] | 16 | 3Sum Closest | Medium | Sort + two pointers |
| [ ] | 18 | 4Sum | Medium | Sort + two pointers (recursive k-sum) |
| [ ] | 31 | Next Permutation | Medium | Pivot + suffix reverse |
| [ ] | 33 | Search in Rotated Sorted Array | Medium | Binary search on rotated array |
| [ ] | 34 | Find First and Last Position | Medium | Two lower/upper bounds |
| [ ] | 48 | Rotate Image | Medium | Transpose + reverse |
| [ ] | 53 | Maximum Subarray | Medium | Kadane / prefix min |
| [ ] | 54 | Spiral Matrix | Medium | Boundary simulation |
| [ ] | 56 | Merge Intervals | Medium | Sort + merge |
| [ ] | 57 | Insert Interval | Medium | Ordered interval merge |
| [ ] | 73 | Set Matrix Zeroes | Medium | Row/col markers |
| [ ] | 75 | Sort Colors | Medium | Dutch national flag |
| [ ] | 128 | Longest Consecutive Sequence | Medium | Hash set expansion |
| [ ] | 152 | Maximum Product Subarray | Medium | Track min/max product |
| [ ] | 153 | Find Minimum in Rotated Sorted Array | Medium | Binary search |
| [ ] | 162 | Find Peak Element | Medium | Binary search on slope |
| [ ] | 167 | Two Sum II | Medium | Two pointers on sorted |
| [ ] | 209 | Minimum Size Subarray Sum | Medium | Sliding window |
| [ ] | 238 | Product of Array Except Self | Medium | Prefix/suffix products |
| [ ] | 560 | Subarray Sum Equals K | Medium | Prefix sum + hash |
| [ ] | 713 | Subarray Product Less Than K | Medium | Sliding window |

## 2. Strings, Stack, Sliding Window (≈22)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 13 | Roman to Integer | Easy | Symbol subtraction rule |
| [ ] | 14 | Longest Common Prefix | Easy | Vertical scanning |
| [ ] | 20 | Valid Parentheses | Easy | Stack of openers |
| [ ] | 28 | Find the Index of First Occurrence | Easy | String matching |
| [ ] | 58 | Length of Last Word | Easy | Reverse scan |
| [ ] | 125 | Valid Palindrome | Easy | Two pointers skipping non-alnum |
| [ ] | 205 | Isomorphic Strings | Easy | Two maps bijection |
| [ ] | 290 | Word Pattern | Easy | Hash bijection |
| [ ] | 392 | Is Subsequence | Easy | Two pointers |
| [ ] | 3 | Longest Substring Without Repeating Characters | Medium | Sliding window + index map |
| [ ] | 5 | Longest Palindromic Substring | Medium | Center expansion / DP |
| [ ] | 6 | Zigzag Conversion | Medium | Row simulation |
| [ ] | 8 | String to Integer (atoi) | Medium | Careful parsing/clamping |
| [ ] | 12 | Integer to Roman | Medium | Greedy value table |
| [ ] | 43 | Multiply Strings | Medium | Grade-school multiplication |
| [ ] | 71 | Simplify Path | Medium | Split + stack |
| [ ] | 76 | Minimum Window Substring | Hard | Sliding window + counts |
| [ ] | 150 | Evaluate Reverse Polish Notation | Medium | Stack |
| [ ] | 151 | Reverse Words in a String | Medium | Split/reverse/join |
| [ ] | 155 | Min Stack | Medium | Auxiliary min stack |
| [ ] | 227 | Basic Calculator II | Medium | Stack + precedence |
| [ ] | 394 | Decode String | Medium | Stack of counts/strings |
| [ ] | 424 | Longest Repeating Character Replacement | Medium | Sliding window + max freq |
| [ ] | 438 | Find All Anagrams in a String | Medium | Fixed-window counts |
| [ ] | 443 | String Compression | Medium | Two pointers |
| [ ] | 567 | Permutation in String | Medium | Fixed-window counts |
| [ ] | 680 | Valid Palindrome II | Easy | Two pointers + one skip |
| [ ] | 739 | Daily Temperatures | Medium | Monotonic decreasing stack |

## 3. Linked Lists (≈15)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 206 | Reverse Linked List | Easy | Three pointers / recursion |
| [ ] | 21 | Merge Two Sorted Lists | Easy | Dummy head |
| [ ] | 141 | Linked List Cycle | Easy | Floyd tortoise-hare |
| [ ] | 142 | Linked List Cycle II | Medium | Meet + restart to entry |
| [ ] | 160 | Intersection of Two Linked Lists | Easy | Two pointers / length diff |
| [ ] | 234 | Palindrome Linked List | Easy | Reverse second half |
| [ ] | 876 | Middle of the Linked List | Easy | Fast/slow pointers |
| [ ] | 2 | Add Two Numbers | Medium | Carry digit sum |
| [ ] | 19 | Remove Nth Node From End | Medium | Dummy + gap pointers |
| [ ] | 24 | Swap Nodes in Pairs | Medium | Pointer rewiring |
| [ ] | 61 | Rotate List | Medium | Find length + reattach |
| [ ] | 86 | Partition List | Medium | Two dummy lists |
| [ ] | 92 | Reverse Linked List II | Medium | Dummy + local reverse |
| [ ] | 138 | Copy List with Random Pointer | Medium | Hash map / interleaving |
| [ ] | 143 | Reorder List | Medium | Find middle + reverse + merge |
| [ ] | 146 | LRU Cache | Medium | Hash map + doubly linked list |
| [ ] | 148 | Sort List | Medium | Merge sort on lists |

## 4. Trees & BST (≈24)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 94 | Binary Tree Inorder Traversal | Easy | Iterative stack |
| [ ] | 100 | Same Tree | Easy | Paired recursion |
| [ ] | 101 | Symmetric Tree | Easy | Mirror recursion |
| [ ] | 104 | Maximum Depth of Binary Tree | Easy | Post-order DFS |
| [ ] | 108 | Convert Sorted Array to BST | Easy | Midpoint recursion |
| [ ] | 110 | Balanced Binary Tree | Easy | Height + flag |
| [ ] | 112 | Path Sum | Easy | DFS with remaining sum |
| [ ] | 144 | Binary Tree Preorder Traversal | Easy | Stack/recursion |
| [ ] | 145 | Binary Tree Postorder Traversal | Easy | Two stacks / reverse |
| [ ] | 226 | Invert Binary Tree | Easy | Swap children |
| [ ] | 235 | Lowest Common Ancestor of BST | Easy | BST ordering descend |
| [ ] | 257 | Binary Tree Paths | Easy | Backtracking path strings |
| [ ] | 543 | Diameter of Binary Tree | Easy | Return height, update global |
| [ ] | 572 | Subtree of Another Tree | Easy | Serialize/tree matching |
| [ ] | 101 | (also) Symmetric | Easy | |
| [ ] | 102 | Binary Tree Level Order Traversal | Medium | BFS queue by level |
| [ ] | 103 | Binary Tree Zigzag Level Order | Medium | BFS + reverse alternate |
| [ ] | 105 | Construct Binary Tree from Preorder/Inorder | Medium | Index map + recursion |
| [ ] | 106 | Construct from Inorder/Postorder | Medium | Index map + recursion |
| [ ] | 113 | Path Sum II | Medium | DFS + path backtracking |
| [ ] | 114 | Flatten Binary Tree to Linked List | Medium | Reverse postorder pointer wiring |
| [ ] | 116 | Populating Next Right Pointers | Medium | Level BFS / pointer leaping |
| [ ] | 173 | Binary Search Tree Iterator | Medium | Explicit stack |
| [ ] | 199 | Binary Tree Right Side View | Medium | BFS last per level / DFS depth |
| [ ] | 230 | Kth Smallest Element in BST | Medium | Inorder |
| [ ] | 236 | Lowest Common Ancestor of Binary Tree | Medium | Postorder return target |
| [ ] | 437 | Path Sum III | Medium | Prefix sums on DFS |
| [ ] | 98 | Validate Binary Search Tree | Medium | Range bounds / inorder |
| [ ] | 662 | Maximum Width of Binary Tree | Medium | Level positions with gaps |

## 5. Heaps, Greedy, Intervals (≈12)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 1046 | Last Stone Weight | Easy | Max-heap |
| [ ] | 215 | Kth Largest Element in an Array | Medium | Min-heap of size k / quickselect |
| [ ] | 347 | Top K Frequent Elements | Medium | Counts + heap/bucket |
| [ ] | 373 | Find K Pairs with Smallest Sums | Medium | Heap over sorted pairs |
| [ ] | 378 | Kth Smallest Element in Sorted Matrix | Medium | Heap / binary search |
| [ ] | 621 | Task Scheduler | Medium | Greedy formula / heap |
| [ ] | 767 | Reorganize String | Medium | Max-heap by frequency |
| [ ] | 253 | Meeting Rooms II | Medium | Sweep/min-heap endpoints |
| [ ] | 435 | Non-overlapping Intervals | Medium | Sort by end greedy |
| [ ] | 452 | Minimum Number of Arrows to Burst Balloons | Medium | Sort by end greedy |
| [ ] | 128 | Longest Consecutive Sequence | Medium | (also arrays/hash) |
| [ ] | 621 | Task Scheduler | Medium | idle slots formula |

## 6. Graphs & Grids (≈20)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 997 | Find the Town Judge | Easy | Degree counts |
| [ ] | 1971 | Find if Path Exists in Graph | Easy | BFS/DFS/DSU |
| [ ] | 1791 | Find Center of Star Graph | Easy | Degree logic |
| [ ] | 200 | Number of Islands | Medium | Flood fill BFS/DFS |
| [ ] | 133 | Clone Graph | Medium | Hash map old→new + DFS/BFS |
| [ ] | 207 | Course Schedule | Medium | Cycle detection (Kahn/DFS) |
| [ ] | 210 | Course Schedule II | Medium | Topological order |
| [ ] | 261 | Graph Valid Tree | Medium | DSU/DFS + edges=n−1 |
| [ ] | 269 | Alien Dictionary | Hard | Topological order on letters |
| [ ] | 323 | Number of Connected Components | Medium | DSU/DFS |
| [ ] | 417 | Pacific Atlantic Water Flow | Medium | Reverse flood from borders |
| [ ] | 542 | 01 Matrix | Medium | Multi-source BFS |
| [ ] | 684 | Redundant Connection | Medium | DSU cycle |
| [ ] | 695 | Max Area of Island | Medium | Flood fill with count |
| [ ] | 743 | Network Delay Time | Medium | Dijkstra |
| [ ] | 787 | Cheapest Flights Within K Stops | Medium | Bellman-Ford layered/BFS |
| [ ] | 994 | Rotting Oranges | Medium | Multi-source BFS time |
| [ ] | 1091 | Shortest Path in Binary Matrix | Medium | BFS 8-dir |
| [ ] | 1584 | Min Cost to Connect All Points | Medium | Prim/Kruskal MST |
| [ ] | 79 | Word Search | Medium | Grid backtracking |
| [ ] | 130 | Surrounded Regions | Medium | Border flood + flip |
| [ ] | 286 | Walls and Gates | Medium | Multi-source BFS |
| [ ] | 1631 | Path With Minimum Effort | Medium | Minimax Dijkstra/union sort |

## 7. Dynamic Programming (≈20)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 70 | Climbing Stairs | Easy | Fibonacci DP |
| [ ] | 746 | Min Cost Climbing Stairs | Easy | 1D DP |
| [ ] | 198 | House Robber | Medium | Skip/take DP |
| [ ] | 213 | House Robber II | Medium | Circle split cases |
| [ ] | 62 | Unique Paths | Medium | Grid DP |
| [ ] | 63 | Unique Paths II | Medium | Obstacles |
| [ ] | 64 | Minimum Path Sum | Medium | Grid DP |
| [ ] | 91 | Decode Ways | Medium | Prefix DP |
| [ ] | 139 | Word Break | Medium | Prefix DP + dictionary |
| [ ] | 279 | Perfect Squares | Medium | Coin-change-style DP |
| [ ] | 300 | Longest Increasing Subsequence | Medium | Patience tails + binary search |
| [ ] | 322 | Coin Change | Medium | Unbounded knapsack min |
| [ ] | 377 | Combination Sum IV | Medium | Order counts DP |
| [ ] | 416 | Partition Equal Subset Sum | Medium | 0/1 subset sum bitset |
| [ ] | 474 | Ones and Zeroes | Medium | 2D capacity DP |
| [ ] | 494 | Target Sum | Medium | Sign assignment DP |
| [ ] | 518 | Coin Change II | Medium | Combinations DP order |
| [ ] | 221 | Maximal Square | Medium | DP max side ending at cell |
| [ ] | 309 | Best Time to Buy/Sell with Cooldown | Medium | State machine DP |
| [ ] | 516 | Longest Palindromic Subsequence | Medium | LCS with reverse / interval DP |
| [ ] | 647 | Palindromic Substrings | Medium | Center expansion / DP |
| [ ] | 1143 | Longest Common Subsequence | Medium | 2D LCS DP |
| [ ] | 714 | Best Time Buy/Sell with Transaction Fee | Medium | State DP |
| [ ] | 97 | Interleaving String | Hard | 2D DP |
| [ ] | 115 | Distinct Subsequences | Hard | Count DP |

## 8. Backtracking, Bit Manipulation, Math & Design (≈20)

| Done | # | Problem | Level | Pattern to notice |
|---:|:--:|---|---|---|
| [ ] | 17 | Letter Combinations of a Phone Number | Medium | Backtracking |
| [ ] | 22 | Generate Parentheses | Medium | Backtracking with balance |
| [ ] | 39 | Combination Sum | Medium | Backtracking with reuse |
| [ ] | 40 | Combination Sum II | Medium | Sort + skip duplicates |
| [ ] | 46 | Permutations | Medium | Swap/used backtracking |
| [ ] | 47 | Permutations II | Medium | Sort + used duplicate skip |
| [ ] | 77 | Combinations | Medium | Choose/unchoose |
| [ ] | 78 | Subsets | Medium | Include/exclude |
| [ ] | 90 | Subsets II | Medium | Sort + duplicate skip |
| [ ] | 131 | Palindrome Partitioning | Medium | Backtracking + pal check |
| [ ] | 93 | Restore IP Addresses | Medium | Backtracking segment rules |
| [ ] | 137 | Single Number II | Medium | Bit counts mod 3 |
| [ ] | 190 | Reverse Bits | Easy | Bit loop |
| [ ] | 191 | Number of 1 Bits | Easy | `n &= n-1` |
| [ ] | 268 | Missing Number | Easy | XOR/Gauss sum |
| [ ] | 338 | Counting Bits | Easy | DP `dp[i]=dp[i>>1]+(i&1)` |
| [ ] | 371 | Sum of Two Integers | Medium | Bitwise add without `+` |
| [ ] | 50 | Pow(x, n) | Medium | Fast exponentiation |
| [ ] | 69 | Sqrt(x) | Easy | Binary search / Newton |
| [ ] | 172 | Factorial Trailing Zeroes | Medium | Count factors of 5 |
| [ ] | 204 | Count Primes | Medium | Sieve |
| [ ] | 7 | Reverse Integer | Medium | Overflow bounds before multiply |
| [ ] | 208 | Implement Trie | Medium | Trie nodes |
| [ ] | 211 | Design Add and Search Words | Medium | Trie + wildcard DFS |
| [ ] | 355 | Design Twitter | Medium | Merge feeds + timestamps |
| [ ] | 380 | Insert Delete GetRandom O(1) | Medium | Dense array + index map |

---

### How to use this ladder

- Aim for **2–4 problems per day**; 30–45 min per problem then read hints/discussion.
- If you fail a problem: categorize (pattern unknown, edge case, complexity, Rust syntax) in `POSTMORTEM.md`, review the matching deep dive in `docs/`, and retry in 2–3 days.
- Once a topic row feels easy, move to the corresponding Hard problems in `src/` and the hints in `HINTS.md`.
- Track progress and confidence in [`PROGRESS_TRACKER.md`](PROGRESS_TRACKER.md).
