# Primer 05: Algorithms, Strings, Math & Geometry Intuition

> How to prove greedy choices, design dynamic programs without guessing, multiply polynomials without floating-point error, search strings in linear time, and write geometry code that never breaks on epsilons.

---

## 1. Greedy Proofs: Never Trust Vibes Alone

A greedy algorithm picks what looks best *right now* and never backtracks. Because most plausible greedy rules are subtly wrong, you need one of two proof templates before shipping (or submitting) one.

### Template A — "Greedy Stays Ahead" (Induction)

Show that after step $k$, your greedy solution $G$ is **at least as good** as any optimal solution $O$ on the progress metric.

**Example — Interval Scheduling (max non-overlapping intervals):** pick the compatible interval with the **earliest finish time**.
- Let $g_1, \dots, g_m$ be greedy's chosen intervals and $o_1, \dots, o_k$ be an optimal schedule, both sorted by finish time.
- **Claim:** $\forall r \le \min(m, k),\; f(g_r) \le f(o_r)$.
- **Base ($r=1$):** Greedy picked the globally smallest finish time, so $f(g_1) \le f(o_1)$.
- **Step:** Assume $f(g_{r-1}) \le f(o_{r-1})$. Since $o_r$ starts after $o_{r-1}$ finishes, $s(o_r) \ge f(o_{r-1}) \ge f(g_{r-1})$, so $o_r$ is *available* when greedy picks $g_r$. Greedy picks the earliest finish among available intervals, hence $f(g_r) \le f(o_r)$.
- **Conclusion:** If $k > m$, then $o_{m+1}$ would start after $f(o_m) \ge f(g_m)$ and be selectable, contradicting greedy terminating at $m$. So $m \ge k$. $\square$

### Template B — Exchange Argument (Cut-and-Paste)

Start with an optimal solution $O$ that differs from greedy $G$. Locate the first difference and **swap** $O$'s choice for $G$'s choice, proving: (1) feasibility is preserved, and (2) cost does not worsen. Repeating eliminates all differences.

| Problem | Greedy Rule | Swap in Optimal Solution $O$ | Why Cost Never Worsens |
| :--- | :--- | :--- | :--- |
| **Huffman Coding** | Merge two lowest-frequency symbols | Swap the two least-frequent symbols $x, y$ into the deepest sibling pair $(a, b)$ | $\Delta\text{cost} = (f_x - f_a)(d_a - d_x) + (f_y - f_b)(d_b - d_y) \le 0$ |
| **Kruskal's MST** | Add lightest edge that creates no cycle | Add greedy edge $e$ to optimal tree $T$; remove heavier edge $e'$ on the induced cycle crossing the same cut | Cycle stays connected (still spanning); $w(e) \le w(e')$ (Cut Property) |
| **Job Sequencing w/ Deadlines** | Highest profit first, latest free slot | If optimal omits a higher-profit job or puts it earlier, swap/shift into the latest free slot | Profit strictly $\ge$; shifting earlier jobs only frees later slots |

> **Red flag:** If swapping requires changing *multiple* unrelated decisions at once, you probably need DP, matroid intersection, or network flow.

---

## 2. The Dynamic Programming Recipe

DP is just **DAG shortest/longest path** over an implicit state graph. Derive every DP with the same six steps:

1. **State:** Minimum tuple of variables that makes future choices conditionally independent of the past (Markov property).
2. **Optimal substructure:** Answer for state $s$ is a deterministic combination of answers for strictly smaller states.
3. **Transition:** Enumerate every legal decision out of $s$ (or pulling into $s$).
4. **Base case:** Trivial terminal states (empty set, length 0/1, leaf node).
5. **Evaluation order:** Topological order of the dependency DAG (bottom-up loop order, or memoized DFS).
6. **Space rolling:** If row $i$ depends only on row $i-1$, keep 2 rows (or 1 row iterated backwards for 0/1 knapsack).

```text
0/1 Knapsack (1D rolling): iterate w from W down to wt[i]  (prevents reusing item i)
Unbounded Knapsack:        iterate w from wt[i] up to W    (allows reusing item i)
```

```text
Tree Rerooting (two O(n) passes):
  Pass 1 (post-order): root ──down──> subtrees    (down[u] = answer inside u's subtree)
  Pass 2 (pre-order):  parent's rest = fold(up[p], prefix[sibs < u], suffix[sibs > u])
                       ──up──> child u            (combine down[u] with up[u] for answer[u])
```

### The Four High-Leverage DP Families

| Family | Typical State | Complexity | Key Trick |
| :--- | :--- | :--- | :--- |
| **Bitmask DP** (TSP, assignment) | `dp[mask][last]` | $O(n^2 2^n)$ | Iterate `mask` ascending; every subset `mask ^ (1<<u)` is strictly smaller. Submask loop: `let mut s = mask; while s > 0 { s = (s - 1) & mask; }` runs in $O(3^n)$ total. |
| **Digit DP** (count $x \in [0, N]$) | `dp[pos][tight][started][aux]` | $O(D \cdot 10 \cdot |\text{aux}|)$ | `tight`: whether prefix equals $N$'s prefix (caps digit at `digits[pos]` vs `9`). Solve `[L, R]` as `f(R) - f(L - 1)`. |
| **Interval DP** (MCM, bursts, palindromes) | `dp[l][r]` | $O(n^3)$ | Evaluate by increasing length `len = r - l + 1`. Split at `k ∈ [l, r)`. Knuth opt drops $O(n^3) \to O(n^2)$ when opt point is monotone. |
| **Tree Rerooting** (all-roots answer) | `down[u]`, `up[u]` | $O(n)$ | Pass 1 (post-order): compute subtree aggregate `down[u]`. Pass 2 (pre-order): pass parent's contribution excluding `u` using prefix/suffix folds (avoids division!). |

---

## 3. Divide & Conquer & The Master Theorem

Split a problem of size $n$ into $a$ subproblems of size $n/b$, then do $f(n)$ work to combine:
$T(n) = a\,T(n/b) + f(n)$. Let $c_{\text{crit}} = \log_b a$.

| Algorithm | Recurrence | Time | Core Trick |
| :--- | :--- | :--- | :--- |
| **Merge Sort** | $2T(n/2) + \Theta(n)$ | $\Theta(n \log n)$ | Balanced split; combine merges two sorted runs in linear time |
| **Binary Search** | $T(n/2) + \Theta(1)$ | $\Theta(\log n)$ | Prunes half the space; zero combine cost |
| **Quickselect** | $T(n/2) + \Theta(n)$ (exp.) | $\Theta(n)$ exp. | Recurse on **one** side only (geometric series $n + n/2 + n/4 + \dots = 2n$) |
| **Karatsuba** | $3T(n/2) + \Theta(n)$ | $\Theta(n^{\log_2 3}) \approx n^{1.585}$ | $(a_1 B + a_0)(b_1 B + b_0)$: compute $z_2 = a_1 b_1$, $z_0 = a_0 b_0$, and $z_1 = (a_1+a_0)(b_1+b_0) - z_2 - z_0$ |
| **Strassen** | $7T(n/2) + \Theta(n^2)$ | $\Theta(n^{\log_2 7}) \approx n^{2.807}$ | 7 clever matrix block products instead of 8; trades 1 mult for extra additions |
| **Closest Pair** | $2T(n/2) + \Theta(n)$ | $\Theta(n \log n)$ | Keep points in strip $|x - x_{\text{mid}}| < \delta$ sorted by $y$; packing bound limits checks to **at most 7** subsequent points |

> **Closest-Pair Packing Intuition:** Each half already has min distance $\ge \delta$. In the $\delta \times 2\delta$ box above a point $p$, partition into 8 squares of side $\delta/2$ — at most 1 point fits per square (diagonal is $\delta/\sqrt{2} < \delta$). So checking the next 7 points by $y$ is exact.

---

## 4. FFT & NTT Intuition

Multiplying degree-$n$ polynomials $A(x)$ and $B(x)$ in **coefficient form** takes $O(n^2)$. In **point-value form** — evaluating both at $m \ge \deg(A)+\deg(B)+1$ points — multiplying is just $C(x_k) = A(x_k) \cdot B(x_k)$ in $O(m)$!

```text
Coefficients A, B ──[ Eval / FFT O(n log n) ]──> Point values Â, B̂
                                                        │ pointwise * O(n)
Coefficients C    <──[ Interp / IFFT O(n log n) ]── Point values Ĉ
```

### Roots of Unity & The Butterfly

Pick the $n$-th roots of unity ($n = 2^k$): their squares **halve** in cardinality!
$(\omega_n^{k + n/2})^2 = (-\omega_n^k)^2 = (\omega_n^k)^2 = \omega_{n/2}^k$.

Split $A(x) = A_{\text{even}}(x^2) + x \cdot A_{\text{odd}}(x^2)$. Then for $k \in [0, n/2)$:
$$A(\omega_n^k) = E_k + \omega_n^k O_k, \qquad A(\omega_n^{k + n/2}) = E_k - \omega_n^k O_k$$

```text
E_k  ────────(+)────────> E_k + w * O_k     (butterfly: 1 mul, 2 add/sub)
         \  /
          \/  w = omega_n^k
          /\
         /  \
O_k  ───(×w)─(-)────────> E_k - w * O_k
```

**Bit-reversal permutation:** Repeatedly splitting even/odd indices sorts indices by their **least-significant bits first**. Pre-permuting `i -> bit_reverse(i)` lets you run Cooley-Tukey **in-place, iteratively**, with sequential cache access on the outer butterfly stages.

### Why NTT Mod `998_244_353` Beats Float FFT

Floating-point FFT (`f64`, 53-bit mantissa) accumulates rounding error and overflows rounding accuracy when coefficients are large or convolutions are long. **Number Theoretic Transform (NTT)** replaces $\mathbb{C}$ with the finite field $\mathbb{F}_p$:

- Choose an **NTT-friendly prime** $p = c \cdot 2^k + 1$: classically $p = 998\,244\,353 = 119 \cdot 2^{23} + 1$, primitive root $g = 3$.
- Because $2^{23} \mid (p - 1)$, exact $2^m$-th roots of unity exist for every $m \le 23$: $\omega_n = g^{(p-1)/n} \bmod p$.
- Inverse NTT simply replaces $\omega_n$ with $\omega_n^{-1}$ and divides every entry by $n \bmod p$. **Zero precision loss, ever.** (For arbitrary-mod convolution, run NTT with 3 primes and combine via CRT.)

```rust
const MOD: u64 = 998_244_353; // 119 * 2^23 + 1
const PRIMITIVE_ROOT: u64 = 3;

fn mod_pow(mut a: u64, mut e: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 { r = r * a % MOD; }
        a = a * a % MOD;
        e >>= 1;
    }
    r
}

fn ntt(a: &mut [u64], invert: bool) {
    let n = a.len();
    assert!(n.is_power_of_two() && n > 0 && n <= 1 << 23, "NTT length must divide MOD-1");
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { a.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let mut wlen = mod_pow(PRIMITIVE_ROOT, (MOD - 1) / len as u64);
        if invert { wlen = mod_pow(wlen, MOD - 2); }
        for i in (0..n).step_by(len) {
            let mut w = 1u64;
            for k in 0..len / 2 {
                let u = a[i + k];
                let v = a[i + k + len / 2] * w % MOD;
                a[i + k] = if u + v >= MOD { u + v - MOD } else { u + v };
                a[i + k + len / 2] = if u >= v { u - v } else { u + MOD - v };
                w = w * wlen % MOD;
            }
        }
        len <<= 1;
    }
    if invert {
        let n_inv = mod_pow(n as u64, MOD - 2);
        for x in a.iter_mut() { *x = *x * n_inv % MOD; }
    }
}
```

---

## 5. Number Theory & Modular Arithmetic

| Tool | Core Identity / Fact | Complexity | When to Use |
| :--- | :--- | :--- | :--- |
| **Binary Exp** | $a^e = (a^2)^{\lfloor e/2 \rfloor} \cdot a^{e \bmod 2}$ | $O(\log e)$ | Modular powers, matrix powers, linear recurrences |
| **Extended GCD** | Finds $(x, y)$ with $ax + by = \gcd(a, b)$ (**Bézout**) | $O(\log \min(a,b))$ | Linear Diophantine eqns, mod inverse mod composite $m$ |
| **Mod Inverse** | Prime $p$: $a^{p-2} \bmod p$ (Fermat); any $\gcd(a,m)=1$: EGCD | $O(\log m)$ | Division in $\mathbb{Z}_m$; Fermat fails silently if $p$ is composite |
| **CRT** | If $\gcd(m_1, m_2)=1$, $x \equiv a_1 \pmod{m_1}, a_2 \pmod{m_2}$ has unique sol mod $m_1 m_2$: $x = a_1 + m_1 \cdot ((a_2 - a_1) m_1^{-1} \bmod m_2)$ | $O(\log m)$ | Reconstructing big answers from several prime moduli |
| **Eratosthenes** | Cross out multiples starting at $p^2$ | $O(n \log \log n)$ | Fast simple prime table up to $\sim 10^8$ |
| **Linear Sieve** | Cross out each composite **once** by its smallest prime factor (`if i % p == 0 { break; }`) | $O(n)$ | Multiplicative functions ($\varphi, \mu, d$) and SPF tables |

### Deterministic Miller-Rabin for `u64`

Fermat's test ($a^{n-1} \equiv 1$) is fooled by Carmichael numbers (e.g. $561$). Write $n - 1 = d \cdot 2^s$ with $d$ odd. For a witness base $a$, compute $x = a^d \bmod n$; $n$ passes base $a$ iff $x = 1$ or repeated squaring $x \leftarrow x^2 \bmod n$ ($s-1$ times) hits $n - 1$ (only trivial square roots of $1 \bmod p$ are $\pm 1$).

- **General probabilistic:** Each random witness catches a composite with probability $\ge 3/4$ (error $\le 4^{-k}$ after $k$ rounds).
- **Exact for all `u64`:** Testing the 12 fixed bases `{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37}` is proven **100% deterministic** (use `u128` for multiplication mod `u64` to avoid overflow).

```rust
/// Returns (g, x, y) with a*x + b*y = g = gcd(a, b).
fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 { return (a, 1, 0); }
    let (g, x1, y1) = egcd(b, a % b);
    (g, y1, x1 - (a / b) * y1)
}

fn mod_inv(a: i128, m: i128) -> Option<i128> {
    let (g, x, _) = egcd(a.rem_euclid(m), m);
    (g == 1).then(|| x.rem_euclid(m))
}
```

---

## 6. String Algorithms: Linear-Time Arsenal

| Algorithm | What It Computes | Time / Space | Core Invariant |
| :--- | :--- | :--- | :--- |
| **Rolling Hash** | Substring hash in $O(1)$ after $O(n)$ prefix | $O(n)$ | Use **double mod** (two independent `(base, mod)` pairs) so birthday collisions drop from $\sim 1/10^9$ to $\sim 1/10^{18}$ |
| **KMP ($\pi$)** | Longest proper prefix of `s[0..=i]` that is also a suffix | $O(n)$ | On mismatch, jump `j = pi[j - 1]`; never back up text cursor `i` |
| **Z-Algorithm** | `z[i] = lcp(s, s[i..])` | $O(n)$ | Maintain rightmost Z-box `[l, r]`; if `i <= r`, initialize `z[i] = min(r - i + 1, z[i - l])` |
| **Manacher** | Odd `d1[i]` & even `d2[i]` max palindrome radii | $O(n)$ | Mirror `i` across rightmost palindrome center `c`: `min(r - i, d[2*c - i])`, then expand |
| **Aho-Corasick** | Simultaneous multi-pattern search | $O(\sum|P| + |T|)$ | Trie + BFS **failure links** (= KMP on a trie) + **dict links** to next terminal state |
| **Suffix Array + LCP** | Sorted suffixes + adjacent LCP (Kasai) | $O(n \log n)$ / $O(n)$ | **Kasai invariant:** `lcp(rank[i]) >= lcp(rank[i-1]) - 1`, so `h` drops by at most 1 per step! |
| **BWT + LF-Mapping** | Reversible clustering transform + backward search | $O(n)$ | Last-to-First property: the $k$-th occurrence of char `c` in `L` maps to the $k$-th `c` in `F`, so `LF(i) = C[L[i]] + rank(L[i], i)` |

```text
Z-box mirroring:
  0         i-l         l               i         r
  [=== A ===] ...       [====== B ======|=== A ===]
                        |<--- matches s[0..r-l+1] --->|
  So s[i..=r] already equals s[i-l..=r-l] -> reuse z[i-l] (clamped to r-i+1)!
```

```rust
/// KMP prefix function: pi[i] = longest proper prefix of p[0..=i] == suffix.
fn kmp_prefix(p: &[u8]) -> Vec<usize> {
    let mut pi = vec![0; p.len()];
    let mut j = 0;
    for i in 1..p.len() {
        while j > 0 && p[i] != p[j] { j = pi[j - 1]; }
        if p[i] == p[j] { j += 1; }
        pi[i] = j;
    }
    pi
}
```

```text
Aho-Corasick failure links (patterns: {"he", "she", "hers", "his"}):
  (root) ──s──> (s) ──h──> (sh) ──e──> (she)*
    │                       │ (fail)     │ (fail)
    └──────────h──────────> (h) ──e──> (he)* ──r──> (her) ──s──> (hers)*
```

### Advanced Automata Intuition (SAM & Eertree)

- **Suffix Automaton (SAM):** Minimal DFA recognizing every suffix (and hence every substring) of `s`. Each state groups substrings sharing the **exact same `endpos` set** (positions where they finish). A **suffix link** connects a state to the longest suffix with a strictly larger `endpos` set — forming a tree with **at most $2n - 1$ states and $3n - 4$ transitions**.
- **Eertree (Palindromic Tree):** Every node is a **distinct palindromic substring**. Edges labeled `c` transform palindrome `P` into `cPc`. Two roots anchor odd (`len = -1`) and even (`len = 0`) lengths; failure links jump to the longest proper palindromic suffix. Adding a character creates **at most 1 new distinct palindrome**, capping total nodes at $n + 2$!

---

## 7. Computational Geometry: Zero-Epsilon Discipline

Floating-point cross products fail on collinear points and near-zero angles. Keep integer coordinates exact with **`i128`** for intermediate products.

```rust
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Pt { x: i64, y: i64 }

/// > 0: CCW (left turn), < 0: CW (right turn), == 0: collinear.
#[inline]
fn orient(a: Pt, b: Pt, c: Pt) -> i128 {
    (b.x as i128 - a.x as i128) * (c.y as i128 - a.y as i128)
  - (b.y as i128 - a.y as i128) * (c.x as i128 - a.x as i128)
}

fn on_seg(a: Pt, b: Pt, p: Pt) -> bool {
    orient(a, b, p) == 0
        && p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}

fn seg_intersect(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let o1 = orient(a, b, c).signum();
    let o2 = orient(a, b, d).signum();
    let o3 = orient(c, d, a).signum();
    let o4 = orient(c, d, b).signum();
    if o1 != o2 && o3 != o4 { return true; }
    (o1 == 0 && on_seg(a, b, c)) || (o2 == 0 && on_seg(a, b, d))
        || (o3 == 0 && on_seg(c, d, a)) || (o4 == 0 && on_seg(c, d, b))
}
```

- **Convex Hull (Andrew's Monotone Chain, $O(n \log n)$):** Sort lexicographically by `(x, y)`. Sweep left-to-right popping while `orient(s[k-2], s[k-1], p) <= 0` for the lower hull; sweep right-to-left with the same check for the upper hull. Use `< 0` instead of `<= 0` only if keeping collinear boundary points.
- **Rotating Calipers ($O(n)$ on hull):** Two antipodal pointers walk counterclockwise around the convex hull, advancing whichever edge makes the smaller angle with the current support direction. Finds diameter, width, and minimum-area enclosing rectangle in linear time.
- **Sweep-Line Paradigm:** Sort events (segment endpoints, rectangle edges) by $x$ and maintain the currently intersected objects ordered by $y$ in a balanced BST. Only **adjacent** elements in the active set can intersect next (Bentley-Ottmann finds all $k$ intersections in $O((n+k)\log n)$).
- **Point-in-Polygon ($O(n)$):**
  - *Ray casting:* count crossings of a horizontal ray right of $p$; use **half-open** y-interval `(y_a <= p.y) != (y_b <= p.y)` so vertices are counted once, never twice.
  - *Winding number:* signed count of full CCW revolutions around $p$ (robust on self-intersecting polygons).
- **Delaunay / Voronoi Duality:** For a point set $P$, the **Voronoi diagram** partitions the plane into cells closest to each site $p \in P$. Its straight-line dual — connecting sites sharing a Voronoi edge — is the **Delaunay triangulation**, uniquely characterized by the **empty circumcircle property** (no site lies strictly inside any triangle's circumcircle), which simultaneously **maximizes the minimum angle** among all triangulations.

```text
Voronoi vertex v (equidistant from a, b, c)  <──>  Delaunay triangle (a, b, c)
Voronoi edge   e (bisector of a, b)          <──>  Delaunay edge (a, b)
Unbounded Voronoi cell                       <──>  Point on Convex Hull of P
```

---

## 8. Randomized Algorithms

| Type | Correctness | Runtime | Examples |
| :--- | :--- | :--- | :--- |
| **Las Vegas** | **Always 100% exact** | Random (fast in expectation) | Randomized Quicksort, Quickselect, **Treaps** |
| **Monte Carlo** | Small bounded error $\epsilon$ | **Always fast** (deterministic bound) | **Freivalds' check**, Miller-Rabin (general), Bloom filters, HyperLogLog, Karger-Stein min-cut (outputs a valid cut; minimum w.h.p. unless verified) |

> Convert Las Vegas $\to$ Monte Carlo by aborting at a timeout. Convert Monte Carlo $\to$ Las Vegas only if you can cheaply verify the answer.

- **Freivalds' Algorithm ($O(n^2)$ matrix verification):** Given $n \times n$ matrices $A, B, C$, check if $AB = C$ without paying $O(n^3)$. Sample a random vector $r \in \{0, 1\}^n$ and check $A(Br) = Cr$ using three $O(n^2)$ matrix-vector products. If $AB \neq C$, let $D = AB - C \neq 0$ with some nonzero entry $d_{ij}$; fixing all $r_k$ except $r_j$ shows at most one choice of $r_j \in \{0,1\}$ zeros out $(Dr)_i$, so $\Pr[Dr = 0] \le 1/2$. Repeating $k$ times drops false-positive probability to $\le 2^{-k}$.
- **Reservoir Sampling (Algorithm R):** Sample $k$ items uniformly from a stream of unknown length $n$ in $O(k)$ space. Fill `res[0..k]` with the first $k$ items; for item index $i \ge k$ (0-based), draw $j \in [0, i]$ and if $j < k$, set `res[j] = item`.
  - *Proof by induction:* Item $i$ enters with prob $k/(i+1)$. Any prior item survives step $i$ with prob $\frac{k}{i} \cdot \left(1 - \frac{k}{i+1} \cdot \frac{1}{k}\right) = \frac{k}{i} \cdot \frac{i}{i+1} = \frac{k}{i+1}$. $\square$
- **Treaps (Cartesian Tree + Random Priorities):** Every node stores `(key, prio)` with a random `prio`. BST-ordered by `key`, heap-ordered by `prio`. By uniqueness of the Cartesian tree, the shape equals inserting keys in a **uniformly random permutation** $\implies$ expected height $O(\log n)$, with dead-simple `split(t, k)` and `merge(l, r)` replacing AVL/RB rotations (and trivial lazy propagation for implicit-key sequence treaps).
