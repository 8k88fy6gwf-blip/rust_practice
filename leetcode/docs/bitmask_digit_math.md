# Bitmask, Digit DP & Number Theory — Theory & Rust Twists

Bitmasks compactly encode subsets and small states; digit DP counts numbers satisfying decimal/binary constraints; number theory/gcd handles geometry and rational identities. These appear across Hard problems because the hard part is usually finding the compact state, not heavy math.

## 1. Bitmask state representation

A bitmask `mask: u32/u64/usize` stores one bit per element of a small universe (`m ≤ ~20`). Operations:

- Test: `mask & (1 << i) != 0`
- Set: `mask | (1 << i)`
- Clear: `mask & !(1 << i)`
- Iterate subsets: `let mut sub = mask; loop { ...; if sub == 0 { break; } sub = (sub - 1) & mask; }`
- Popcount: `mask.count_ones()`
- Lowest set bit: `mask & mask.wrapping_neg()` (unsigned)

Problems:

| Problem | Mask meaning | Technique |
|---|---|---|
| 37 Sudoku | digits present in row/col/box (9 bits) | backtracking constraints |
| 51 N-Queens | used columns, diagonals (up to 3n bits) | recursion + bit tricks |
| 691 Stickers | covered positions of target (≤15 bits) | BFS/DP over masks |
| 1125 Smallest Team | covered required skills (≤16 bits) | shortest path/set cover over masks |
| 943 Shortest Superstring | used word subset (n≤12 after dedup) | Held-Karp DP `(mask,last)` |
| 864 Keys & Doors | collected keys (≤6 bits) | BFS state `(r,c,mask)` |
| 982? / 2376 Special Integers | used decimal digits (≤10 bits) | digit scanning with used-mask |
| 600 Non-consecutive Ones | previous bit state only | Fibonacci/digit counting |

**Complexity caution:** `O(2^m)` is feasible only for small `m`; dedupe/compress items or prune dominated masks (1125) when possible.

## 2. Digit DP & combinatorial counting

Goal: count integers `≤ N` satisfying digit constraints without iterating to N.

General method:

1. Count shorter lengths separately (if leading zeros are not allowed).
2. Scan digits of N from most significant to least significant. At each position, consider allowed digits **strictly smaller** than N's digit, count valid suffixes freely (`d^remaining` or falling factorial/DP), add to answer.
3. If N's digit itself is allowed and doesn't violate constraints, continue; otherwise break.
4. If full scan matches N, include N itself.

Examples:

- **233 Number of Digit One:** for each position `factor = 10^k`, count ones contributed by that digit place using `high, cur, low`:
  - `high * factor` complete cycles,
  - plus `if cur > 1 { factor } else if cur == 1 { low + 1 } else { 0 }`.
- **902 Numbers At Most N Given Digit Set:** digit set has no 0 (leading zero handled); choices smaller than digit × `d^remaining`; if digit not in set stop; final +1.
- **600 Non-negative Without Consecutive Ones:** binary digit scan; `fib[k]` counts valid k-bit suffixes; whenever bit is 1 add suffix degeneracy, stop if previous bit was 1.
- **2376 Count Special Integers:** no repeated digit; shorter lengths = `9 * P(9, len-1)`; scan digits with used mask; count allowed smaller digits × `P(10-used-1, remaining)`.
- **440 K-th Lexicographical Order:** prefix subtree counts (`count(prefix)` walking multiples of 10) is counting without explicit digit DP.

**Pitfalls:** leading zeros count differently; negative or zero N; result fitting `i32` (use `i64` intermediate); off-by-one in `remaining` exponent; digit 0 allowed interior but not first.

## 3. Bit manipulation fundamentals

- Signed vs unsigned shifts: use unsigned (`u32/u64/usize`) for bit operations; shifting by >= bit-width panics in debug/UB in C; mask carefully.
- `i32::MIN`/`MAX` sentinels in geometric/DP code: `i32::MIN / 2` avoids overflow when adding; `wrapping_add` rarely needed with careful sentinels.
- Testing bits of a positive integer: `(n >> k) & 1` with `u32`/`u64`.
- Parity/popcount; power-of-two checks `n > 0 && (n & (n-1)) == 0`.
- Subset DP iteration order: for Held-Karp 943, loop masks and last; for BFS subset states, queue masks by distance.

## 4. Number theory & gcd

- **149 Max Points on a Line:** slope `(dy / g, dx / g)` with `g = gcd(|dy|,|dx|)`; canonical sign (`dx > 0 || dx == 0 && dy > 0`); vertical and duplicates handled separately. Without gcd, equal slopes don't hash equal (`2/4` vs `1/2`).
- **587 Convex hull cross products:** orientation = `(b.x-a.x)*(c.y-a.y) - (b.y-a.y)*(c.x-a.x)`; sign tells left/right/collinear turn; use `i64/i128` to avoid overflow.
- **564 Closest Palindrome:** mirror arithmetic needs `i128`/careful powers of ten to avoid overflow near `10^18`.
- **2448 Weighted median:** cumulative weighted cost crossing half; uses 64-bit multiplication (`value * cost` up to 1e17) — `i64` range ~9e18 sufficient.
- **164 Maximum Gap:** bucket width integer ceiling `(diff + n - 2)/(n - 1)`; pigeonhole guarantees answer in different buckets.
- **24 Game / floating division:** epsilon comparisons; no exact rational needed.

## 5. Overflow, casts, and arithmetic in Rust

Rust integer rules are stricter/looser than C/Python in specific ways:

- Debug builds panic on overflow; release builds wrap silently. Never rely on either: choose types explicitly.
- Casting between integer types with `as` **truncates** and sign-extends/zero-extends silently. Prefer `i64::from(x)`, `u64::try_from(x)`, or checked conversions for values that may grow.
- `usize` subtraction underflow panics in debug (`i - 1` when i=0); always guard or use `checked_sub`.
- `i32::abs()` panics for `i32::MIN` in debug; use `i64`/`unsigned_abs`.
- Fast/safe pattern: compute in `i64`, store result in `i32` if problem guarantees bounds:
  ```rust
  let v = (a as i64) * (b as i64);
  ```
- `i128` is available and fast enough for geometry/closest-palindrome intermediate values. For big cross products (coordinates up to 1e9), `i64` is enough (product 1e18 fits, difference can overflow? `(dx*dy)` ~4e18 fits i64 9.22e18; safer i128).
- `u64`/`u32` masks: shifts by `i` require `1u32 << i` with `i < 32`; use `usize` for mask counts up to 64? `1usize << m` if m<64 on 64-bit; otherwise Vec<bool> states.

## 6. Modular arithmetic

- **730 Count Different Palindromic Subsequences**, **552**, etc. use `MOD = 1_000_000_007`.
- Addition/subtraction: Rust `%` gives remainder with sign of dividend (negative!) — after subtracting, use `(a - b).rem_euclid(MOD)` or `(a - b + MOD) % MOD`; C `%` same negative behavior; Python `%` yields non-negative for positive modulus (different!).
- Multiplication fits `i64` if operands < 1e9 (product < 1e18 < 9.22e18). If multiplying three or values near i64 max, use `i128` or modular multiplication.
- Use `i64` accumulators, reduce periodically to avoid overflow.

## Rust twists — representative patterns

- **Used-digit mask for decimal:** `(mask >> d) & 1`, set `mask | (1 << d)`; iterate digits of n with `let mut digits=Vec::new(); let mut x=n; while x>0 { digits.push((x%10) as usize); x/=10; } digits.reverse();` or `n.to_string().bytes()`.
- **Falling factorial / permutation counts:** precompute small `perm[used][remaining]` table or loop multiply `10-used-k`; avoid recomputing inside digit loops.
- **Held-Karp DP (943):** `dp: Vec<Vec<i32>>` sized `(1<<n) × n`, `i32::MAX` sentinel; parent array for reconstruction; masks ascending ensures smaller masks done before supersets.
- **Mask subset BFS (691/1125):** `dist: Vec<i32>` sized `1<<m`; queue `VecDeque<usize>`; applying action computes `new_mask`; skip if dist set; return dist when full mask reached. If team reconstruction needed, store `parent`/action arrays or BFS levels.
- **Rust `HashSet`/`Vec` for small fixed universes:** prefer arrays/Vec indexed by mask for speed and determinism.
- **`checked_*` methods** (`checked_add`, `checked_mul`, `checked_shl`) are useful in input-validated code; for LeetCode constraints, fixed wider types are simpler/faster.

## C / Python contrasts

- **C:** signed overflow UB; shifts on signed types undefined for overflow; must use `unsigned` for bit ops and `long long/__int128` for products; gcd custom function; no hash maps for slope pairs without custom implementation.
- **Python:** integers arbitrary precision remove overflow worries; `math.gcd`, `pow`, `int.bit_count()`; negative modulo semantics non-negative; bit ops on negative ints use infinite two's complement (careful with bit masks); slower loops mean masks/counting formulas still matter.
- **Rust:** no UB from signed overflow (debug panic/release wrap), `u32/u64/i128` clear; requires explicit casts and care with `usize`; strong types for masks; bit ops deterministic; `count_ones`/`leading_zeros` equivalents available.

## Checklist

- Is mask universe small enough? Any dominated states removable?
- Digit DP: leading zeros, digit constraints, `remaining` count formula, include N at end.
- Overflow types: sums/products/casts chosen deliberately; no `as` narrowing without guarantee.
- Modulo: handle negative subtraction with rem_euclid/add MOD; reduce periodically.
- Geometry/gcd: normalize direction sign, handle duplicate/vertical cases.
- Subset iteration order topological (ascending masks or BFS levels).

## Exercises

1. Compute answer for 233 by hand for n=13 and n=100 using the digit formula.
2. Implement 600 with a suffix DP array `f[k][prev_bit]` and compare with the Fibonacci combinatorial formulation.
3. Prove the pigeonhole bound in 164 for non-divisible `diff/(n-1)` and write the integer-ceiling bucket width.
4. In 730, derive the three matching-endpoint cases using first/last equal char positions; check modulo subtraction sign.
5. For 943 (n=12), estimate DP states and memory `(1<<12)*12`; optimize by storing only lengths + parent.
