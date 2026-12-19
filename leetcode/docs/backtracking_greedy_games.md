# Backtracking, Greedy & Games — Theory & Rust Twists

These three families are about search and decisions: **backtracking** explores a tree of choices with pruning; **greedy** makes locally optimal choices with an exchange-argument proof; **game search** classifies positions by win/loss/draw or minimax values.

## 1. Backtracking framework

Generic template:

```text
fn dfs(state):
    if accepting(state): record / return true
    for choice in candidates(state):
        if valid(choice, state):
            make(choice)
            dfs(state')
            undo(choice)      # restore state
```

Key quality factors:

1. **State representation** allowing O(1) make/undo and pruning.
2. **Candidate ordering** (e.g., sort descending in partition/k-similar problems to find solutions earlier).
3. **Duplicate elimination** at the same recursion depth (remove invalid parentheses, expressions, subset permutations).
4. **Symmetry breaking / bounds** (assignment to identical workers, 1723; trie pruning in word search).

### Examples in this crate

- **37 Sudoku Solver:** choose empty cell, iterate digits not conflicting in row/col/box bitmasks; recurse; restore masks. Prune via row/col/box masks; selecting most constrained cell optional.
- **51 N-Queens:** row-by-row placement; `cols`, `diag1`, `diag2` bitmasks; build board strings at bottom.
- **212 Word Search II / 79?** trie-guided DFS over grid; mark visited by mutating board char and restoring; remove found word from trie to prune.
- **140 Word Break II:** memoized DFS over suffixes; output-sensitive string building.
- **282 Expression Add Operators:** split operand substrings (skip leading zeros), track `eval` and last operand for multiplication precedence; prune if no way to reach target (optional bounds).
- **301 Remove Invalid Parentheses:** precompute unmatched counts, DFS with removal budget; skip duplicate removal choices.
- **57? 24 Game:** pick pairs, combine with six operations, recurse on reduced multiset with floating epsilon.
- **854 K-Similar Strings:** BFS/DFS swapping first mismatch with matching chars; visited states.
- **1125 Smallest Team / 943 Shortest Superstring:** backtracking/reconstruction on top of bitmask DP (store parent choices rather than re-exploring full space).
- **95? no; 1723 Minimum Time Jobs:** binary search T + backtracking assign jobs to k workers with load bounds, sort jobs descending, skip equal-load workers, stop on first fit.

**Complexity & correctness:** backtracking is exponential in worst case; pruning + memoization determine feasibility. Correctness requires that every valid solution corresponds to exactly one root-to-leaf path (or duplicates are explicitly deduped) and undo restores state exactly.

## 2. Greedy algorithms & exchange arguments

A greedy choice is safe when it is **locally optimal** and admits an **exchange argument** showing some optimal solution can be transformed to include it without worse cost.

- **135 Candy:** left pass ensures `candy[i] > candy[i-1]` if rating higher; right pass ensures constraint from right by max; two passes cover both directional constraints independently (because constraints form a DAG/path).
- **871 Minimum Refueling Stops:** among all stations reachable with current fuel, always refuel at the station with maximum fuel when needed (max-heap); exchange argument: replacing any smaller choice by the largest reachable fuel improves future reach. If no reachable station → -1.
- **45? not in set; 435? no; 410 Split Array Largest Sum:** binary search feasibility uses greedy count of segments: pack as much as possible under limit T; greedy minimizes number of segments for a fixed T, so feasible iff greedy count ≤ k.
- **2141 Max Running Time:** feasibility `sum min(battery,t) >= n*t`; binary search; resource pooling. Greedy/flow-like condition because batteries can supply arbitrary time up to min(b, t) across n machines.
- **887 Super Egg Drop:** DP recurrence coverage; choosing moves based on optimal strategy (not greedy but minimax DP); binary search over t.
- **969? not present; 975 Odd Even Jump:** DP + ordered map choices (choose exact next larger/smaller), not greedy.
- **560? no; 122? no; 1221? no; 763? no** — the greedy proofs here are largely exchange/counting arguments + heaps.

**Greedy proof checklist:**
1. Define feasible partial solution and objective.
2. Exchange lemma: given any optimal solution, swap its first choice with greedy choice; show feasibility and no worse cost.
3. Induction / matroid-like properties for repeated choices.
4. When ties/negative values exist, verify greedy still dominates; if not, switch to DP/binary search.

## 3. Game search & retrograde analysis

- **913 Cat and Mouse:** finite directed state graph `(mouse, cat, turn)` with terminal states (mouse at 0 → mouse wins; mouse==cat → cat wins). Draws possible due to cycles.
  - **Retrograde BFS algorithm:**
    - Build outdegree counts for every state.
    - Initialize queue with terminal states labeled win/loss for the player identified.
    - Pop state `u`; for each predecessor `p` (states that can move to `u`):
      - If `u` is losing for the mover at `u`, then `p` is winning for its mover.
      - Else decrement remaining outdegree of `p`; if it hits 0, all moves from `p` lead to opponent wins ⇒ `p` is losing.
    - States never resolved are draws (0).
  - Correctness sketch: BFS computes the least fixed point of win/loss attractor; unresolved cycles are exactly draws under optimal play.
- **24 Game:** exhaustive search over pairwise operation reductions with floating tolerance (or exact rational arithmetic if desired); can be seen as game where you choose operation sequence.
- **818 Race Car:** BFS over `(pos,speed)` state space (shortest instruction sequence); DP over sequences of A/R runs is alternative. State pruning bounds needed.
- **679 24 Game:** only small state, memo not required; dedupe pair results to reduce.

## Rust twists

### Backtracking & mutable state
- Keep recursion arguments by value/indices; pass `&mut Vec<...>` for path and separate mutable bitmask counters (e.g., `u32 masks` by value if cheap).
- **Undo** state after recursion: push/pop, set/reset visited, restore modified board char (`grid[r][c] = old`).
- **Avoid simultaneous mutable borrows:** e.g., in Word Search, get `let ch = board[r][c];` then recurse; don't hold a `&mut` reference to a node across mutation of the same collection. Index-based trie children (`usize`) avoid `Rc<RefCell>` borrow conflicts.
- **Recursion depth:** Sudoku/N-Queens depth small (≤81/8); Word Search depth up to cells; shortest superstring DP avoids exponential recursion; 1723 depth n≤12.
- **Deduplication:** `HashSet<String>` in 301; skip candidates equal to previous at same depth in sorted loops; in 140 memoize by index.
- **Closures/helper functions:** capture only needed state; use struct fields or explicit arguments to satisfy borrow checker.

### Greedy/heap
- **`BinaryHeap<T>` is max-heap:** 871 uses it directly for max fuel; min-heap via `Reverse`.
- Sorting tuples/closures: `sort_unstable_by(|a,b| ...)`; for stations sort by position; for jobs sort descending by time.
- Use `i64` for fuel/positions/cost sums; check reachability with `start + fuel` arithmetic.
- For binary search feasibility, structure `fn feasible(&self, t: i64) -> bool` as a pure closure/method; keep states local.

### Game search
- Encode states compactly: `(m, c, turn)` into `usize`; flat arrays `Vec<i32>` for outcome and `Vec<u8>` outdegree. Use `VecDeque<usize>`.
- Generate predecessors on the fly (reverse moves): for mouse turn, predecessor mouse positions that can move to current mouse position, same cat, opposite turn; easier to precompute reverse adjacency or iterate all neighbors? For small `n≤50`, build adjacency lists for state transitions reversed once.
- Label arrays with sentinel `-1` unknown, `0` draw, `1` mouse win, `2` cat win; avoid borrow conflicts by indexing vector, not holding refs.

## C / Python contrasts

- **C:** backtracking with raw arrays/recursion; manual bitsets/`uint64_t`; no built-in HashSets/Maps for dedupe (need custom or sort); greedy heaps manual; game state arrays static/fixed; overflow and bounds care.
- **Python:** recursion + `set` dedupe + `lru_cache` very concise for backtracking/game memo; `heapq` min-heap; arbitrary integers; `functools`; watch recursion limit and exponential runtime; `float` comparisons for 24 Game need epsilon.
- **Rust:** enums/structs for frames, `HashSet`/`HashMap` for dedupe, `BinaryHeap<Reverse>` for heaps, bitmasks with `u32/u64`; borrow checker requires careful index-based state and undo; no stack overflow protection—use iterative or keep depth modest.

## Checklist

- Does every solution path respect constraints checked incrementally (pruning early)?
- Is undo complete (all mutated structures restored)?
- Are duplicate candidate paths suppressed (sorting + skip/visited/memo)?
- Greedy: can you state the exchange argument? If not, reconsider DP/search.
- Binary search feasibility: monotone predicate and safe bounds.
- Game states: include all state, terminal classification, unresolved = draw; outdegree counting correct for predecessors/parallel edges.
- Heap ordering: max vs min; ties deterministic if required.
- Integer/float safety: i64 for sums, epsilon for 24 Game, no f64 when exact arithmetic is simpler.

## Exercises

1. Implement 37 Sudoku with most-constrained-cell selection and compare search nodes vs naive first-empty-cell.
2. Write an exchange proof for 871 Refueling Stops; then find a counterexample if greedy chose *nearest* station instead of max fuel.
3. For 301 Remove Invalid Parentheses, justify why skipping duplicate removal at the same recursion level avoids redundant identical strings.
4. Build the state graph for 913 Cat and Mouse on a small graph by hand and run retrograde BFS; identify a draw state.
5. In 1723, explain why sorting jobs descending is essential for pruning; try an unsorted small instance and measure branch count.
