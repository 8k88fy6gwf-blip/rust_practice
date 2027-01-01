# Computer Science Theory, Complexity & Distributed Systems

A rigorous yet concise reference spanning asymptotics, amortized analysis,
complexity classes, formal languages, information theory, and distributed consensus.

---

## 1. Asymptotics, Recurrences & Master Theorem

### Asymptotic Notation (for large `n`)
- **`O(g(n))`** (upper): `exists c > 0, n_0` s.t. `0 <= f(n) <= c * g(n)`.
- **`Omega(g(n))`** (lower): `exists c > 0, n_0` s.t. `0 <= c * g(n) <= f(n)`.
- **`Theta(g(n))`** (tight): both `O(g(n))` and `Omega(g(n))`.
- **`o(g(n))`** (strict upper): `lim_{n->inf} f(n) / g(n) = 0`.

### Master Theorem
For `T(n) = a * T(n / b) + f(n)` with `a >= 1`, `b > 1`, let `c* = log_b(a)`
(the critical leaf-work exponent, `n^(log_b a)`):

| Case | Condition comparing `f(n)` vs `n^c*` | Tight Bound `T(n)` | Example |
| :-: | :--- | :--- | :--- |
| **1** | `f(n) = O(n^(c* - eps))` (leaves win) | `Theta(n^c*)` | Strassen: `7T(n/2)+n^2` -> `n^2.807` |
| **2** | `f(n) = Theta(n^c* * log^k n)` (`k>=0`) | `Theta(n^c* * log^(k+1) n)` | MergeSort: `2T(n/2)+n` -> `n log n` |
| **3** | `f(n) = Omega(n^(c* + eps))` + regular | `Theta(f(n))` (root wins) | `2T(n/2)+n^2` -> `Theta(n^2)` |

*(Regularity for Case 3: `a * f(n/b) <= k * f(n)` for some `k < 1` and large `n`.)*
For non-polynomial gaps like `T(n) = 2T(n/2) + n / log n`, use Akra-Bazzi or a
recursion tree (`n * sum_{i} 1/(log n - i) = Theta(n log log n)`).

---

## 2. Amortized Analysis

Amortized analysis bounds the *average* cost per operation over **any**
worst-case sequence of `m` ops (no probabilistic assumptions!).

| Method | Mechanism | Best For |
| :--- | :--- | :--- |
| **Aggregate** | Sum exact total cost `T(m)` and divide by `m` | Simple periodic spikes (`Vec`) |
| **Accounting** | Assign amortized fee `c_hat >= 0`; stash surplus as credit | Clear per-element ownership |
| **Potential** | Define `Phi(D) >= Phi(D_0)`; `c_hat_i = c_i + Phi(D_i) - Phi(D_{i-1})` | Trees, DSU, dynamic resizing |

Telescoping sum gives: `sum c_i = sum c_hat_i - (Phi(D_m) - Phi(D_0)) <= sum c_hat_i`.

### Worked Example: `Vec` Doubling (`cap` doubles `1->2->4->...`)
- **Aggregate:** `n` pushes copy `1 + 2 + 4 + ... + n < 2n` items. Total `< 3n`,
  so **`O(1)`** per push.
- **Accounting:** Charge **`$3`** per push: `$1` pays to insert, `$2` stays as
  credit on the new element. When capacity doubles from `k` to `2k`, the `k/2`
  newly added items hold `2 * (k/2) = k` credits — exact cost to copy all `k`!
- **Potential:** Set `Phi = 2 * len - cap` (always `>= 0` since `len >= cap/2`).
  - *Normal push:* `c_hat = 1 + (2 - 0) = 3`.
  - *Resize push (`len = cap = k`):* `Phi_before = k`, `Phi_after = 2(k+1) - 2k = 2`.
    `c_hat = (k + 1) + (2 - k) = 3`! Every push is strictly `3`.

*(Splay trees use `Phi = sum_x log(size(x))` to prove `O(log n)` amortized access;
DSU uses a level-based potential over Ackermann strata for `O(a(n))`.)*

---

## 3. Complexity Classes & Reductions

```text
  [ P ]  subseteq  [ NP ]  cap  [ coNP ]
                     |
          [ NP-Complete ] = NP cap NP-Hard
          (3-SAT, Clique, Vertex Cover, TSP-dec, Subset Sum)
```

- **`P`:** Decision problems solvable by a deterministic TM in poly-time `O(n^k)`.
- **`NP`:** Yes-instances have a poly-size certificate verifiable in poly-time
  (equivalently, solvable by a nondeterministic TM in poly-time).
- **`coNP`:** No-instances have a poly-time verifiable certificate (e.g., UNSAT,
  TAUTOLOGY). Open whether `P = NP` or `NP = coNP`.
- **`NP-Hard`:** At least as hard as every problem in `NP` via poly-time
  many-one reduction (`A <=_p B`).
- **`NP-Complete`:** Both in `NP` and `NP-Hard`. By Cook-Levin, **SAT** (and
  **3-SAT**) is NP-Complete.

### Classic Reduction Chain (To Prove `B` Is NP-Hard, Reduce Known `A <=_p B`!)
1. **3-SAT -> Clique (`k` clauses):** Create 3 vertices per clause (1/literal).
   Connect vertices from *different* clauses iff literals aren't negations
   (`x` vs `!x`). Formula is SAT iff graph has a **`k`-clique**.
2. **Clique -> Independent Set -> Vertex Cover:** Complement graph flips
   `k`-clique to `k`-independent set; `V \ I` is a `(|V|-k)`-vertex cover.
3. **3-SAT -> Subset Sum:** Base-10 digit columns (one per variable, one per
   clause) prevent carries; target has `1`s in variable columns and `3`s in
   clause columns (add two `1`-slack numbers per clause so `1,2,3` true literals
   all reach `3`, while `0` true literals can reach at most `2`).

```text
3-SAT <=_p Clique <=_p Independent Set <=_p Vertex Cover
  |                                             |
  +---> 3-Coloring / Subset Sum ---> Partition / Knapsack
```

### Coping with NP-Hardness
- **Approximation:** Guarantee ratio `rho` in poly-time (e.g., greedy 2-approx
  for Vertex Cover by picking both endpoints of a maximal matching; `1 - 1/e`
  for Max Coverage; PTAS for Euclidean TSP).
- **FPT (Fixed-Parameter Tractable):** Runtime `O(f(k) * n^c)` where parameter
  `k` is small (e.g., Vertex Cover of size `k` in `O(1.2738^k + kn)` via branching
  and kernelization; treewidth DP in `O(2^tw * n)`).

---

## 4. Formal Languages & Automata

### Chomsky Hierarchy
| Type | Language | Grammar Rule | Automaton | Parsing |
| :-: | :--- | :--- | :--- | :--- |
| 3 | Regular | `A -> aB \| a` | DFA / NFA | `O(n)` |
| 2 | Context-Free | `A -> gamma` | Pushdown (PDA) | `O(n^3)` CYK/Earley |
| 1 | Context-Sensitive | `uAv -> u gamma v` | Linear Bounded | PSPACE |
| 0 | Rec. Enumerable | `alpha -> beta` | Turing Machine | Undecidable |

### Regular Languages
- **DFA == NFA == Regex** (Kleene + Rabin-Scott subset construction).
  *Thompson's construction* builds an `O(|R|)`-state NFA with epsilon moves from
  a regex; simulating the NFA state set gives guaranteed `O(|R| * n)` matching
  (immune to catastrophic backtracking!).
```text
Concat (ab):   (s) -a-> ( ) -eps-> ( ) -b-> (f)
Union  (a|b):  (s) -eps-> (a) -eps-> (f)
               (s) -eps-> (b) -eps-> (f)
Star   (a*):   (s) -eps-> (a) -eps-> (f)  (+ bypass s->f, loopback a->a)
```
- **Pumping Lemma (disproof tool):** If `L` is regular, there exists `p >= 1`
  such that any `s in L` with `|s| >= p` splits as `s = xyz` with `|xy| <= p`,
  `|y| >= 1`, and `xy^i z in L` for all `i >= 0`. Contradicts `L = {a^n b^n}`.

### Context-Free Grammars (CFG)
- **CYK (`O(n^3 * |G|)`):** Requires Chomsky Normal Form (`A -> BC` or `A -> a`);
  interval DP `dp[l][r]` holds nonterminals deriving `s[l..r)`.
- **Earley:** Handles *arbitrary* CFGs (no CNF conversion) in `O(n^3)` worst,
  `O(n^2)` unambiguous, **`O(n)`** for LR-like grammars.
- **Ambiguity:** Two distinct parse trees for one string (e.g., dangling `else`).

### Turing Machines & the Halting Problem
**Theorem:** No Turing machine `H(M, x)` decides whether TM `M` halts on `x`.
**Proof (diagonalization):** Suppose `H` exists. Construct machine `D(M)`:
```text
D(M):
  if H(M, M) == "halts": loop forever
  else:                  halt
```
Run `D(D)`. If `D(D)` halts, then `H(D, D) == "halts"`, so `D(D)` loops. If it
loops, then `H(D, D) != "halts"`, so `D(D)` halts. Contradiction. QED.
*(By **Rice's Theorem**, every non-trivial semantic property of a TM's language
is undecidable.)*

---

## 5. Information Theory & Coding

### Shannon Entropy & Source Coding
For discrete distribution `P(x)`, the surprise is `-log2 P(x)` bits. Entropy is
expected surprise: **`H(X) = -sum_x P(x) * log2 P(x)`** bits/symbol.
- **Source Coding Theorem:** Any lossless uniquely decodable code has expected
  length `L >= H(X)` bits/symbol (can achieve `H(X) <= L < H(X) + 1` per symbol,
  and approach `H(X)` via block coding).
- **Prefix-Free Codes & Kraft Inequality:** No codeword is a prefix of another.
  Codeword lengths `l_1, ..., l_m` allow a prefix-free binary code iff
  **`sum_i 2^(-l_i) <= 1`**.

### Entropy Coders Compared
- **Huffman:** Optimal symbol-by-symbol prefix tree (`O(n log n)` greedy merge
  of two lowest frequencies). Wastes up to 1 bit/symbol when `P(x)` isn't a
  power of 2 (e.g., `P(a) = 0.99` still costs 1 bit!).
- **Arithmetic Coding:** Maps the entire message to a sub-interval of `[0, 1)`,
  achieving fractional bits (`-> H(X)`), at higher CPU cost per symbol.
- **ANS / tANS (Zstandard, LZFSE):** Asymmetric Numeral Systems encode state as
  a single integer `x' ~ x / P(s)`. Matches arithmetic compression ratio with
  Huffman-like table-lookup speed!

### Channel Capacity & Error Correction (ECC)
- **Shannon-Hartley / Noisy Channel:** Reliable rate `R < C` exists; for AWGN,
  `C = B * log2(1 + S/N)` bits/sec. Above `C`, error probability stays bounded away from 0.
- **Hamming distance `d_min`:** Minimum bit flips separating any two valid codewords.
  - Detects up to **`d_min - 1`** bit errors.
  - Corrects up to **`floor((d_min - 1) / 2)`** bit errors.
  - *Example:* Hamming(7,4) has `d_min = 3` -> detects 2, corrects 1 bit flip.

```rust
/// Compute parity syndrome for Hamming(7,4); 0 means no single-bit error.
/// Bits indexed 1..=7 (bit 0 unused), positions 1, 2, 4 are parity bits.
fn hamming74_syndrome(word: u8) -> u8 {
    let mut syn = 0u8;
    for pos in 1..=7u8 {
        if (word >> pos) & 1 == 1 { syn ^= pos; }
    }
    syn // non-zero syn directly equals the flipped 1-based bit position!
}
```

---

## 6. Distributed Systems Theory

### Logical Time & Causal Ordering
Physical clocks drift. Define **happens-before** (`a -> b`) via local order,
send-before-receive, and transitivity. Events with neither `a -> b` nor
`b -> a` are **concurrent** (`a || b`).
- **Lamport clock:** `L = max(L, msg_L) + 1` on receive. Guarantee:
  `a -> b ==> L(a) < L(b)` (one-way only!).
- **Vector clock (`V[0..n]`):** increment your own component on every local event;
  on receive set `V = max(V, msg)` and then increment your own component too.
  Exact iff: **`a -> b <==> V(a) < V(b)`** (detects concurrency!).

```text
P0: [1,0] --send-->            [3,1]   (msg carries [1,0])
P1:          [1,1] --send--> [2,2]     [1,0] < [2,2] (causal!)
```

### Fundamental Impossibility Results
- **Two Generals Problem:** Over an unreliable channel that can drop messages
  forever, no deterministic protocol achieves common knowledge (attack/abort)
  in bounded messages (proof: drop the last message by induction!).
- **FLP Impossibility (1985):** In an *asynchronous* network (unbounded message
  delays), **no** deterministic consensus protocol tolerates even **1** unannounced
  crash failure. *(Systems bypass FLP using randomization or partial synchrony
  + timeouts, e.g., Raft/Paxos.)*
- **CAP & PACELC:** Under a network partition (**P**), choose Consistency (**C**)
  or Availability (**A**). **PACELC** adds: **E**lse (no partition), trade
  Latency (**L**) vs Consistency (**C**).

### Consistency Models & Quorums
- **Linearizability** (strongest, single-object): reads see the latest completed
  write in real-time order.
- **Serializability** (multi-object transactions): equivalent to *some* serial
  execution order. (**Strict serializability** = both!)
- **Eventual consistency:** if writes stop, replicas converge; stale reads allowed.
- **Quorum intersection (Dynamo-style `N` replicas):** Require **`R + W > N`**
  (so read and write quorums share `>= 1` node with latest version) and
  `W > N / 2` (so concurrent writes don't conflict invisibly).

### Consensus: Paxos / Raft Safety Invariants
Requires **`2f + 1`** nodes to tolerate `f` crash failures (majority quorum).
```text
Term t:   Client -> Leader (append log[i,t])
                     |-- AppendEntries --> Follower 1 (ack)
                     |-- AppendEntries --> Follower 2 (ack)  [majority!]
                     v
                commit log[i,t] -> apply to state machine
```
- **Election safety:** At most one leader per `(term / ballot)`.
- **Log matching:** If two logs share index `i` and term `t`, all entries `<= i`
  are identical.
- **Leader completeness:** A committed entry is present in *every* future leader
  (enforced because voters reject candidates with stale logs!).
- **Two-phase commit analogy:** *Prepare/Vote* (learn prior accepted values)
  then *Accept/Append* (commit once a majority acknowledges).

### Byzantine Fault Tolerance (BFT)
When `f` nodes can lie, equivocate, or collude arbitrarily (malicious faults):
- **Minimum nodes:** **`N = 3f + 1`** (e.g., 4 nodes to survive 1 traitor).
  *Intuition:* Wait for `N - f` replies (since `f` may be silent). Up to `f` of
  those may be lying; we need honest replies to strictly outvote liars, and
  two quorums of size `N - f` must intersect in `>= f + 1` nodes (at least 1
  honest): `2(N - f) - N >= f + 1  ==>  N >= 3f + 1`.

### Quick Theorem / Bound Cheat Sheet
| Result | Key Bound / Statement |
| :--- | :--- |
| **Master Theorem** | Compare `f(n)` against `n^(log_b a)` |
| **Cook-Levin** | SAT is NP-Complete (`NP <=_p SAT`) |
| **Rice's Theorem** | Non-trivial semantic TM properties are undecidable |
| **Kraft Inequality** | Prefix code exists iff `sum 2^(-l_i) <= 1` |
| **Shannon Bound** | Lossless rate `>= H(X)`; noisy rate `< C` |
| **FLP** | No det. consensus w/ 1 crash in async network |
| **Crash vs BFT** | `2f + 1` (crash/Raft) vs `3f + 1` (Byzantine/PBFT) |
| **Quorums** | `R + W > N` (read sees latest write); `W > N/2` |
