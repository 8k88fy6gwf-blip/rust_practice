# Mathematical Puzzles, Invariants, Brainteasers & Game Theory

A compact guide to the structural proofs, game-theoretic theorems, probability
tricks, and classic puzzles that sharpen algorithmic intuition.

---

## 1. Core Proof & Puzzle Tools

### Invariants
An **invariant** is a property `I(state)` that remains unchanged across every
legal move. To prove state `B` is unreachable from `A`, show `I(A) != I(B)`.
- *Examples:* sum mod `k`, parity of inversions (15-puzzle), signed weighted
  sum of tiles, count of odd-degree vertices (always even by Handshaking Lemma).

### Monovariants (Termination & Well-Ordering)
A **monovariant** is a quantity `M(state)` in a well-ordered set (usually `N`)
that strictly decreases (or increases) on every move. By well-ordering, no
infinite decreasing sequence exists in `N`, so the process *must* terminate.
- *Examples:* number of inversions, potential energy `sum(x_i^2)` in smoothing
  processes, distance to a convex hull, lexicographic tuple `(a, b)`.

### Parity & Chessboard Coloring
Color states (2-coloring, 3-coloring, diagonal stripes) so every move consumes
or changes colors uniformly. Comparing color counts of start vs end state
immediately rules out impossible tilings, tours, and coin flips.

### Pigeonhole Principle (PHP)
If `n + 1` pigeons occupy `n` holes, at least one hole holds `>= 2` pigeons.
Generalized: `kn + 1` pigeons -> some hole has `>= k + 1`.
- *Trick:* The hard part is choosing the *holes* (remainders mod `n`, unit
  sub-squares inside a square, subsets with equal sums).

### Extremal Principle
Consider the **minimum**, **maximum**, **closest**, or **longest** object in a
finite non-empty set. Extremality forces rigid local structure (e.g., if every
line through two points contains a third, pick the point-line pair with
smallest positive distance -> contradiction: Sylvester-Gallai theorem).

### Working Backwards
Start from the target/terminal state and invert moves. When the forward tree
branches wildly but the backward path is constrained (single winning move,
last round of a game, final pile size), backward induction makes the answer
obvious.

### Symmetry & Copycat Strategy
Pair up legal moves or board cells via reflection or 180-degree rotation. If
player 1 places the first piece on the center (winning symmetry), player 1 can
mirror player 2's every move and never run out of legal moves (assuming finite
board, no capture interference).

---

## 2. Combinatorial Game Theory

### Impartial vs Partisan Games
- **Impartial:** Both players have identical legal moves from any state
  (e.g., Nim, subtraction games, Kayles).
- **Partisan:** Available moves depend on whose turn it is (e.g., Chess, Go,
  Hackenbush).
- Under *normal play*, the player who cannot move loses. (*Misere*: wins.)

### N-Positions and P-Positions
Every acyclic finite impartial game partitions states into two sets:
- **P-position** (*Previous* player wins): every move leads to an **N**-position.
  Terminal states (no moves) are **P**-positions.
- **N-position** (*Next* player wins): *at least one* move leads to a **P**-position.

```text
State u is P  <==>  for all u -> v,  v is N
State u is N  <==>  exists  u -> v,  v is P
```

### Nim & the XOR Theorem (Bouton, 1901)
Heaps `(a_1, a_2, ..., a_k)`; a move shrinks one heap to any strictly smaller
non-negative integer. Define the nim-sum `S = a_1 ^ a_2 ^ ... ^ a_k`.

**Theorem:** `(a_1, ..., a_k)` is a **P-position iff `S == 0`**.

**Proof (3 lines verifying the N/P axioms):**
1. *Terminal:* `(0, ..., 0)` has `S = 0`.
2. *From `S == 0`:* Changing a single `a_i` to `a_i' != a_i` changes `S` to
   `S ^ a_i ^ a_i' = a_i ^ a_i' != 0`. Every move lands in `S != 0`.
3. *From `S != 0`:* Let `b` be the highest set bit of `S`. Some heap `a_i` must
   also have bit `b` set (since XOR of bit `b` is 1). Set `a_i' = a_i ^ S`.
   Because bit `b` flips `1 -> 0` and no higher bit changes, `a_i' < a_i` (a
   legal shrinking move!). The new nim-sum is `S ^ a_i ^ (a_i ^ S) = 0`. QED.

### Sprague-Grundy Theorem
Every state `u` of any finite acyclic impartial game is equivalent to a single
Nim heap of size `G(u)` (its **Grundy number** / **nimber**):
```text
G(u) = mex({ G(v) : u -> v })    where mex(S) = smallest natural number not in S
```
For a **disjunctive sum** of independent games `u_1 + u_2 + ... + u_k`:
`G(u_1 + ... + u_k) = G(u_1) ^ G(u_2) ^ ... ^ G(u_k)`.
Thus the combined game is **P** iff the XOR of Grundy numbers is `0`.

*Worked example (subtraction game `S = {1, 3, 4}`):*
| `n` | `0` | `1` | `2` | `3` | `4` | `5` | `6` | `7` | `8` | `9` |
| :--- | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| Moves to | `-` | `0` | `1` | `2,0` | `3,1,0` | `4,2,1` | `5,3,2` | `6,4,3` | `7,5,4` | `8,6,5` |
| `G(n)` | `0` | `1` | `0` | `1` | `2` | `3` | `2` | `0` | `1` | `0` |

Notice period 7: `0, 1, 0, 1, 2, 3, 2, ...`. So `G(n) = G(n % 7)`, meaning
`n` is losing iff `n % 7 in {0, 2}`.

```rust
fn mex(vals: &[usize]) -> usize {
    let mut seen = vec![false; vals.len() + 1];
    for &v in vals { if v < seen.len() { seen[v] = true; } }
    seen.iter().position(|&b| !b).unwrap()
}

fn grundy_subtraction(max_n: usize, moves: &[usize]) -> Vec<usize> {
    let mut g = vec![0usize; max_n + 1];
    let mut next = Vec::with_capacity(moves.len());
    for n in 1..=max_n {
        next.clear();
        for &m in moves { if n >= m { next.push(g[n - m]); } }
        g[n] = mex(&next);
    }
    g
}
```

### Minimax & Alpha-Beta Pruning
For zero-sum partisan games, MAX maximizes score and MIN minimizes it.
Alpha-beta carries `[alpha, beta]` — the best score MAX can already guarantee
and the best score MIN can already guarantee. Prune whenever `alpha >= beta`.

```text
          MAX  (alpha=-inf, beta=+inf)
         /   \
      MIN=3   MIN (beta<=3)
      /  \    /  \
     3    5  2   [X] <-- pruned! MIN already gets <=2, MAX won't pick it
```

```rust
fn alphabeta(node: Node, depth: u32, mut alpha: i32, mut beta: i32, maxp: bool) -> i32 {
    if depth == 0 || node.is_terminal() { return node.eval(); }
    if maxp {
        let mut best = i32::MIN;
        for child in node.moves() {
            best = best.max(alphabeta(child, depth - 1, alpha, beta, false));
            alpha = alpha.max(best);
            if alpha >= beta { break; } // beta cut-off
        }
        best
    } else {
        let mut best = i32::MAX;
        for child in node.moves() {
            best = best.min(alphabeta(child, depth - 1, alpha, beta, true));
            beta = beta.min(best);
            if alpha >= beta { break; } // alpha cut-off
        }
        best
    }
}
```
With ideal move ordering, alpha-beta reduces branching from `b^d` to `O(b^(d/2))`.

---

## 3. Probability & Expected Value Puzzles

### Linearity of Expectation (No Independence Needed!)
For *any* random variables `X_1, ..., X_n`:
`E[X_1 + ... + X_n] = E[X_1] + ... + E[X_n]`.

- **Coupon Collector (`n` distinct coupons):** After collecting `k` distinct
  types, probability of a new one is `(n - k) / n`, so expected draws is
  `n / (n - k)`. Total: `E = sum_{k=0}^{n-1} n/(n-k) = n * H_n ~ n (ln n + gamma)`.
- **Hat Check (fixed points in random permutation):** Let `I_i = 1` if person
  `i` gets their own hat. `E[I_i] = 1/n`. Total expected matches:
  `sum_{i=1}^n 1/n = 1` (independent of `n`!). Note: `P(0 matches) -> 1/e`.

### Monty Hall & Bayes' Rule
You pick door 1; host (who *knows* where the car is) opens a goat door (say 3)
and offers to switch to door 2.
- `P(car at 1) = 1/3`, `P(host opens 3 | car at 1) = 1/2` -> joint `1/6`.
- `P(car at 2) = 1/3`, `P(host opens 3 | car at 2) = 1`   -> joint `1/3`.
- Posterior: `P(car at 2 | host opens 3) = (1/3) / (1/6 + 1/3) = 2/3`. Always switch.
*(Intuition: switching wins iff your initial 1/3 pick was wrong -> 2/3.)*

### Gambler's Ruin & Random Walks
Start at `$k`, win `$1` with prob `p`, lose `$1` with prob `q = 1 - p`, stop at
`$0` or `$N`.
- **Fair (`p = 1/2`):** `P(hit N) = k / N`. Expected steps: `E[T] = k * (N - k)`.
  *(Proof: `M_t = X_t` is a martingale -> `k = N * p_win`; `X_t^2 - t` is a
  martingale -> `k^2 = N^2 * (k/N) - E[T]` -> `E[T] = k(N-k)`.)*
- **Biased (`p != q`):** With `r = q / p`, `P(hit N) = (1 - r^k) / (1 - r^N)`.
- **1D Symmetric Walk Recurrence (Polya):** Returns to 0 with prob `1`, but
  expected return time is **infinite**. Same in 2D (prob `1`); in 3D, escape
  probability is strictly positive (`P(return) ~ 0.3405`).

### Expected Coin Flips for Patterns (`HH` vs `HT`)
Fair coin flipped until pattern appears:
- **Wait for `HT`:** Get first `H` in `E = 2` flips. Then wait for `T` (another
  `2` flips; getting `H` keeps us waiting for `T`!). Total: **`E[HT] = 4`**.
- **Wait for `HH`:** Let `E_0 = E[HH]`, `E_1 =` expected extra after one `H`.
  `E_0 = 1 + 0.5*E_1 + 0.5*E_0` and `E_1 = 1 + 0.5*0 + 0.5*E_0`.
  Solving: `E_1 = 4`, **`E[HH] = 6`**.
- *Casino martingale check:* A fresh `$1` bettor joins every flip betting on
  the pattern (doubling on match). At stopping time `T`, casino payout equals
  overlap prefixes: `HH` pays `4 + 2 = 6`; `HT` pays `4` (no self-overlap!).

---

## 4. Ten Classic Worked Puzzles

### 1. Mutilated Chessboard
- **Problem:** Remove two opposite corners from an 8x8 board. Can 31 dominoes
  (1x2) tile the remaining 62 squares?
- **Insight:** Chessboard coloring.
- **Proof:** Opposite corners share the same color, leaving 32 of one color and
  30 of the other. Every domino covers 1 black + 1 white. **Impossible.**

### 2. Poisoned Wine
- **Problem:** 1000 bottles, exactly 1 poisoned (kills in 24h). What is the
  minimum number of testers to find it in 24h?
- **Insight:** Binary encoding (information theory: `ceil(log2(1000)) = 10`).
- **Answer:** **10 testers.** Label bottles `0..999` in binary. Tester `i`
  drinks every bottle whose `i`-th bit is `1`. The dead testers' bitmask
  spells the poisoned bottle index (`2^10 = 1024 >= 1000`).

### 3. Bridge and Torch
- **Problem:** 4 people cross a bridge at night with 1 torch (max 2 at once).
  Speeds: 1, 2, 5, 10 minutes. Minimize total crossing time.
- **Insight:** Pair the two slowest together so they don't both pay their cost.
- **Answer:** **17 min** (not naive 19):
  `(1,2)->2`, `1<-1`, `(5,10)->10`, `2<-2`, `(1,2)->2`. Total `2+1+10+2+2 = 17`.

### 4. 100 Prisoners & Boxes
- **Problem:** 100 prisoners enter a room one by one; each may open up to 50 of
  100 boxes containing a random permutation of `1..100` to find their number.
  All must succeed.
- **Insight:** Follow permutation cycles instead of guessing independently.
- **Proof:** Prisoner `i` opens box `i`, then the box matching the slip inside.
  All succeed iff the permutation has **no cycle of length > 50**.
  For any `L > 50`, at most one cycle has length `L`, with prob `1/L`.
  `P(fail) = sum_{L=51}^{100} 1/L ~ ln(2) ~ 0.69` -> **`P(win) ~ 31.18%`**.

### 5. Josephus Problem
- **Problem:** `n` people in a circle; every 2nd person is eliminated. Who
  survives? (1-indexed)
- **Insight:** After `n - 2^m` eliminations (where `2^m <= n < 2^(m+1)`),
  exactly `2^m` remain and the current holder always survives.
- **Answer:** Write `n = 2^m + L` (`0 <= L < 2^m`). Winner is **`2L + 1`**
  (equivalently: rotate the binary representation of `n` left by 1 bit!).

### 6. Egg Drop (`2` Eggs, `100` Floors)
- **Problem:** Minimize worst-case drops to find the highest safe floor `F`.
- **Insight:** Equalize worst-case drops: if egg 1 survives drop `k`, step size
  shrinks by 1 so total drops `(drops so far + linear scan)` stays constant.
- **Answer:** Smallest `x` with `x(x+1)/2 >= 100` -> **`x = 14`** (`14+13+..+1 = 105`).
  General DP: `dp[e][d] = 1 + dp[e-1][d-1] + dp[e][d-1]` = max floors covered
  with `e` eggs and `d` drops.

### 7. Weighing Coins (Balance Scale)
- **Problem:** 12 coins, 1 counterfeit (heavier *or* lighter, unknown). Find it
  and its sign in 3 balance weighings.
- **Insight:** Ternary info theory. Each weighing gives 3 outcomes (`<, =, >`),
  yielding `3^3 = 27 >= 2 * 12 = 24` possible states.
- **Solution:** Split `A={1..4}`, `B={5..8}`, `C={9..12}`. Weigh `A` vs `B`:
  - `A == B`: suspect is in `C`; weigh `C1 C2 C3` vs 3 genuine (`G`), then
    finish in 1 weighing (`C1` vs `C2` if unequal, else `C4` vs `G`).
  - `A < B` (symmetry covers `A > B`): weigh `A1 A2 B1` vs `A3 B2 G`:
    ```text
    =  -> {A4(-), B3(+), B4(+)}   weigh B3 vs B4  (tie => A4 light)
    <  -> {A1(-), A2(-), B2(+)}   weigh A1 vs A2  (tie => B2 heavy)
    >  -> {A3(-), B1(+)}          weigh A3 vs G   (tie => B1 heavy)
    ```
  Every branch separates `<= 3` hypotheses cleanly on weighing 3.

### 8. 100 Blue-Eyed Islanders
- **Problem:** 100 blue-eyed logicians (no mirrors, cannot discuss eyes) know
  everyone else's eye color. A guru announces publicly: "At least one of you has
  blue eyes." Whoever deduces their color leaves at midnight. What happens?
- **Insight:** Induction on *common knowledge* `k`.
- **Proof:** For `k=1`, the blue-eyed sees 0 others -> leaves night 1. For `k=2`,
  each sees 1 other; when they don't leave night 1, both deduce `k>=2` and leave
  night 2. By induction, all **100 leave together on night 100**.

### 9. Ants on a Stick
- **Problem:** `n` ants walk on a 1m stick at 1m/s in arbitrary directions;
  on collision they bounce and reverse. Max time until all fall off?
- **Insight:** Ants are indistinguishable; a bounce is identical to passing
  straight through while swapping labels.
- **Answer:** **`<= 1` second** (in general, `max_i` of each ant's distance to
  the end it initially faces, divided by speed).

### 10. Pirate Gold
- **Problem:** 5 rational pirates (`A..E`, senior to junior) split 100 coins.
  Senior proposes; majority (`>= 50%` including proposer) passes it, else
  proposer is thrown overboard. What does `A` propose?
- **Insight:** Backward induction (bribe the cheapest 50% with `+1` coin).
- **Trace:**
  - `2 left (D,E)`: `D` keeps all -> `(100, 0)`.
  - `3 left (C,D,E)`: `C` bribes `E` with 1 -> `(99, 0, 1)`.
  - `4 left (B,C,D,E)`: `B` bribes `D` with 1 -> `(99, 0, 1, 0)`.
  - `5 left (A..E)`: `A` bribes `C` and `E` with 1 -> **`(98, 0, 1, 0, 1)`**.

---

## 5. Quick Strategy Heuristic Table

| Smell in the Problem | Reach For |
| :--- | :--- |
| "Can you ever reach state B from A?" | Invariant or coloring / parity |
| "Must the process stop?" | Monovariant (well-ordering on `N`) |
| "Prove two objects share property X" | Pigeonhole Principle (pick the holes!) |
| "Find the min N / adversarial optimal" | Extremal Principle or Info Theory (`log_k`) |
| "Who wins with optimal play?" | N/P positions, Grundy `mex`, or Copycat |
| "Find expected number of X" | Linearity of expectation (indicator vars) |
| "Wait for coin pattern / hitting time" | Markov linear equations or Martingale |
| "Sequential game with elimination" | Backward induction |
