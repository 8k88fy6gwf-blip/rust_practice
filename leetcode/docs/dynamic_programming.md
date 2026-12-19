# Dynamic Programming — Theory & Rust Twists

Dynamic programming (DP) solves problems by combining **optimal solutions of overlapping subproblems**. Two conditions must hold:

1. **Optimal substructure** — an optimal solution to a state can be built from optimal solutions to smaller states.
2. **Overlapping subproblems** — the same subproblem is reached many times (otherwise plain recursion/divide-and-conquer suffices).

A DP design is: **state definition → transition → base cases → evaluation order (topological order) → answer**. Most bugs come from an imprecise state (missing info like "carrying k extra boxes"), wrong iteration order, or overflow.

## 1. Linear / sequence DP

- One-dimensional scans where `dp[i]` depends on earlier indices.
- Examples:
  - **72 Edit Distance**: `dp[i][j] = min(dp[i-1][j]+1, dp[i][j-1]+1, dp[i-1][j-1]+ (a[i-1]!=b[j-1]))`. Rolling rows reduce memory to O(min(m,n)).
  - **188 Best Time IV**: state machine over transactions; two arrays `hold[j]`/`cash[j]`. Order of updates matters (must not use the same day twice).
  - **132 Palindrome Partitioning II**: palindrome table + prefix DP.
  - **1044?** belongs to string structures (suffix automaton), but rolling-hash binary search is also a DP-like check.
- **Theory tip:** if a transition needs "the previous row and previous column", rolling arrays work; if it needs arbitrary earlier states, keep full structure or reconstruct parent pointers.

## 2. Interval DP

State is a contiguous range `[l, r]`, evaluated by increasing length. Typical complexity O(n³).

- **312 Burst Balloons**: choose the **last** balloon burst in `(l, r)`. Last-burst reverses dependencies so neighbors `l-1, r+1` act as boundaries.
- **546 Remove Boxes**: state adds `k` equal-colored boxes attached to one side. Compress runs to avoid redundant states.
- **664 Strange Printer**: `dp[l][r] = dp[l+1][r]+1`; if `s[l]==s[k]`, combine `dp[l+1][k-1]+dp[k][r]`.
- **730 Count Different Palindromic Subsequences**: inclusion-exclusion on matching endpoints using nearest same-character occurrences.
- **Correctness intuition:** interval DP is structural induction on interval length; partition by the **last/first distinguished operation** so subintervals are independent. Wrong "last operation" choice either double-counts (need dedupe) or misses cases.

## 3. State-machine / automaton DP

- State is a small tuple capturing all constraints needed for future transitions.
- **552 Student Attendance II**: `(A_count ∈ {0,1}, trailing_L ∈ {0,1,2})` = 6 states.
- **600 Non-negative Without Consecutive Ones**: bit-scan with state "previous bit was 1", Fibonacci counting.
- **818 Race Car / 895?** Race Car can be BFS/DP on instruction sequences; the state is `(position, speed)`.

## 4. Digit DP & combinatorial counting

- Count numbers satisfying digit constraints under `≤ N`.
- Pattern: count shorter lengths, then scan N's digits left→right; at each position count valid smaller choices × free-suffix counts; if the prefix matches N, continue.
- Problems:
  - **233 Number of Digit One** — place-value formula (`high*factor + ...`).
  - **902 Numbers At Most N Given Digit Set** — digit set + free suffix powers.
  - **600 Non-negative No Consecutive Ones** — Fibonacci suffix counts.
  - **2376 Count Special Integers** — no repeated digits; track used-digit mask and falling-factorial counts.
  - **440 K-th Smallest in Lexicographical Order** — prefix-tree subtree counts (a counting DP without building the tree).

## 5. Bitmask / subset DP

- When the state involves a subset of a small universe (`m ≤ ~20`), encode it as an integer mask.
- **691 Stickers to Spell Word**: mask of target positions covered; applying a sticker greedily covers additional positions.
- **1125 Smallest Sufficient Team**: mask of covered skills, DP/BFS over masks.
- **943 Shortest Superstring**: Held-Karp DP `(mask, last)` + overlap costs — TSP-shaped.
- **Sudoku/ N-Queens** (backtracking deep dive) also use bitmasks, but as *constraint summary* rather than DP state.
- Complexity `O(2^m · m · transitions)`; keep `m` small or prune.

## 6. Path / grid DP with synchronized positions

- **741 Cherry Pickup**: two simultaneous walkers from `(0,0)` to `(n-1,n-1)` at same step `t`; state `(r1, r2)`, columns derived `c = t - r`.
- **1463 Cherry Pickup II**: rows processed sequentially; state `(c1,c2)`; 9 transitions.
- **403 Frog Jump**: state `(stone_index, last_jump)` stored as sets per stone.
- **975 Odd Even Jump**: `dp[i][parity]` from right to left with ordered map (see geometry/order-statistics deep dive).

## 7. Top-down memo vs bottom-up

| | Top-down (memoized DFS) | Bottom-up (iteration) |
|---|---|---|
| Expression | Mirrors recurrence directly | State order must be explicit |
| Only visits needed states | Yes | Computes all states |
| Rust concerns | Recursion depth, `&mut` memo borrows, `HashMap`/`Vec<Option<T>>` | Index order bugs, memory layout |
| C concerns | Stack overflow, manual memo tables | Manual nested loops |
| Python concerns | `@lru_cache` very easy, recursion limit | Nested lists memory |

## Rust twists

- **No `lru_cache`:** Use `Vec<Option<T>>` for dense integer states, `Vec<Vec<Option<i32>>>` for 2D, or `HashMap<(usize,usize,usize), i32>` for sparse/irregular states. `std::collections::HashMap` has SipHash by default (slower than C hash tables; fine for these constraints).
- **Recursive `&mut` memo borrows:** Compute the recursive child values into locals before mutating the memo (`if let Some(v) = memo[...] { return v; } let val = solve(...); memo[...] = Some(val); val`) — don't hold a borrow of the memo across the recursive call.
- **`usize` underflow:** DP transitions like `i - 1` need `if i > 0` guards; Rust panics on underflow in debug and wraps in release (silent bug with optimizations).
- **Overflow:** use `i64` where sums/products can exceed 32-bit (e.g., 327 Count Range Sum, 2448 weighted cost). Rust debug panics on overflow; release wraps silently — be deliberate. `i64::MIN/4` is a common unreachable sentinel instead of `i32::MIN` (adding to it overflows).
- **`Vec<Vec<i32>>` vs flat `Vec<i32>`:** `n×n` vector rows are easy and cache-reasonable for `n≤500`; for heavy interval DP (n up to 1000) a flat `vec![0; n*n]` with `idx = i*n+j` avoids pointer indirection and row allocations.
- **Borrow-friendly memo with output:** for `140 Word Break II`, return `Vec<String>` and memoize `Vec<String>` per index; compute before insert; clone when returning.
- **Reconstruction:** store parent/choice arrays separately (`Vec<usize>`/`Vec<i8>`) rather than cloning strings per state (e.g., 943).
- **Slicing strings:** LeetCode ASCII inputs let you work on `s.as_bytes()` for O(1) indexed comparisons; `&str` slicing must respect UTF-8 char boundaries and allocates/copies less than `String`.

## C / Python contrasts

- **C:** 2D arrays need manual allocation (`int **` or flat `int*`), recursion depth risks stack overflow, and signed overflow is UB. Use `int64_t` for sums and `size_t` for indices; explicit `memset` for `-1` sentinels works only for `0xFF` patterns or `-1` on two's complement.
- **Python:** `@functools.lru_cache` gives memoization without boilerplate; lists are flexible; integers are arbitrary precision (no overflow). Watch recursion limit and memory of `n×n` lists. Performance may need iterative conversion or bitsets for tight constraints.

## Checklist

- Is the state information *complete* (every future-relevant fact included)?
- Is the dependency graph acyclic and evaluated in topological order (by length/row/bitmask)?
- Are base cases and empty/intervals of length 0/1 handled with padding/sentinels consistently?
- Are there duplicate paths/subproblems that double-count (use inclusion-exclusion/dedupe/visited)?
- Overflow bounds (`i32` vs `i64`) and sentinel arithmetic safe?
- Could memory be reduced (rolling rows, flat array, `u32` masks) without breaking reconstruction?
- Recursion depth bounded; iterative version if n large.

## Exercises

1. Re-derive `546 Remove Boxes` recurrence from the "last operation" perspective; why does the `k` dimension make it correct where a plain interval DP fails?
2. Write 312 Burst Balloons with a flat `Vec<i64>` and measure against `Vec<Vec<i64>>` for n≈300.
3. Implement 552 Student Attendance with a 6-state transition matrix and explain how matrix exponentiation would handle n up to 1e9.
4. Convert 1125 Smallest Sufficient Team from BFS-by-team-size to DP storing predecessors; compare memory.
5. Explain why `dp[i][j]` in 730 needs `rem_euclid`/positive modulo in Rust/C but Python's `%` handles negative values naturally.
