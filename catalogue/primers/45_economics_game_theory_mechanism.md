# Primer 45: Economics, Game Theory & Mechanism Design — Markets, Incentives & Computational Economics

> Microeconomics, game theory, auctions, matching, mechanism design, econometrics/causal inference, market microstructure, and Rust for simulation and policy experiments.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Microeconomics: demand/supply, utility, equilibrium, welfare | [Primer 29 — Finance & Quant](29_finance_quantitative_systems.md) |
| 2 | Game theory: Nash, extensive form, repeated games, evolution | `ALG-51`, `ALG-52` |
| 3 | Mechanism design, auctions, matching, public choice | [Primer 42 — PQC & Crypto Engineering](42_post_quantum_cryptography.md) for secure auctions |
| 4 | Econometrics, causal inference, agent-based simulation | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |

Economics studies how agents allocate scarce resources under incentives and constraints. Mathematical models clarify tradeoffs but rely on assumptions that must be tested empirically; policy conclusions require careful uncertainty analysis.

## Microeconomics and markets

Consumers maximize utility subject to budget; producers minimize cost/profit; demand and supply aggregate to market equilibrium where quantity demanded equals supplied. Elasticity measures responsiveness; surplus/welfare analysis evaluates policy effects (taxes, subsidies, price controls, externalities). Perfect competition vs monopoly/oligopoly yields different pricing and efficiency. Information asymmetry (adverse selection, moral hazard, signaling, screening) explains insurance, labor, and credit frictions.

Financial markets connect to economics via asset pricing, risk premia, liquidity, and market microstructure (order books, market makers, adverse selection, price discovery). Behavioral economics incorporates bounded rationality, biases, heuristics, and context-dependent preferences; models must predict out-of-sample behavior, not just tell stories.

## Game theory

Normal-form games specify players, strategies, and payoffs. A **Nash equilibrium** is a strategy profile where no player gains by unilateral deviation; mixed strategies randomize to make opponents indifferent. Dominance, iterated elimination, and minimax (zero-sum) refine/solve games. Extensive-form games model sequential moves, imperfect information, subgame perfection, and credible threats; backward induction solves finite perfect-information games.

Repeated games can sustain cooperation via trigger strategies and folk theorems when players are patient enough. Evolutionarily stable strategies and replicator dynamics model population dynamics. Cooperative games study coalitions, Shapley value, core, and bargain solutions. Mechanism design reverses the question: design rules so self-interested agents reveal information and act efficiently (revelation principle, incentive compatibility, individual rationality).

```rust
// Best response and pure Nash check for symmetric 2x2 coordination game.
pub fn is_pure_nash(payoffs: [[(i32, i32); 2]; 2], profile: (usize, usize)) -> bool {
    let (a, b) = (profile.0, profile.1);
    // Row player: no better column at same row.
    let row_best = payoffs[a][b].0 >= payoffs[a][1 - b].0;
    // Column player: no better row at same column.
    let col_best = payoffs[a][b].1 >= payoffs[1 - a][b].1;
    row_best && col_best
}
```

## Auctions, matching, and mechanism design

Auction formats: first-price, second-price (Vickrey), English/Dutch, all-pay, combinatorial. In private-value independent settings, second-price auctions are strategy-proof (truthful bidding is dominant) and revenue-equivalent to first-price under standard assumptions (Myerson). Reserve prices, collusion, shill bidding, and budget constraints complicate real markets. Sponsored-search auctions use generalized second price/VCG variants; incentive properties and revenue/quality tradeoffs matter.

**Matching markets** (Gale-Shapley `ALG-51`, school choice, residency matches, kidney exchange) use deferred acceptance and related mechanisms; stability, strategy-proofness, and distributional objectives may conflict (Impossibility results). **Mechanism design** formalizes social choice, Arrow/Gibbard-Satterthwaite impossibilities, VCG mechanisms, and multi-dimensional mechanism design.

Blockchain/DAOs use mechanism design plus cryptography: commit-reveal, VRF lotteries, staking/slashing, quadratic voting/funding, prediction markets. Beware Sybil identities and speculative/regulatory risks; code does not make an incentive scheme manipulation-proof.

## Econometrics, causal inference, and simulation

Correlation is not causation. Causal questions need identification strategies: randomized experiments (A/B tests), instrumental variables, regression discontinuity, difference-in-differences, synthetic control, and matching. Potential outcomes framework defines ATE/ATT/CATE; check overlap, balance, and sensitivity to unobserved confounding. Estimation (OLS/IV/logit/probit, GMM, panel fixed effects, time series/ARIMA/GARCH) requires assumptions; report standard errors/clustering, specification checks, and out-of-sample validation.

Agent-based modeling and market simulations explore emergent dynamics, but calibrate/validate carefully and avoid overfitting; run sensitivity analysis and document random seeds. Economics is often about distributional effects and incentives, not just total surplus; present tradeoffs transparently.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `ndarray` / `nalgebra` | Linear algebra, regression, optimization |
| `polars` / `arrow` | Panel data, event studies, large datasets |
| `statrs` | Distributions, statistical tests |
| `argmin` | Numerical optimization (calibration, ML) |
| `petgraph` | Networks, matching graphs, flow models |
| `serde` / `csv` | Data ingestion and experiment configs |
| `rand_chacha` / `rayon` | Reproducible simulations and Monte Carlo |

## Reproducibility and ethics

Pre-register analyses where possible; keep data/code/version manifests; separate exploratory vs confirmatory results; report effect sizes and uncertainty; avoid p-hacking and misleading charts. Economic advice affects people; disclose assumptions, conflicts, and limitations. Never present educational simulations as investment or policy recommendations.

## Hands-on exercises

1. Solve 2x2 games for pure/mixed Nash equilibria and verify best-response conditions.
2. Implement Vickrey and first-price auctions with simulated private values; compare bids/revenue and test truthfulness.
3. Run Gale-Shapley under preference perturbations and compare proposer/receiver welfare.
4. Implement a difference-in-differences event study on synthetic panel data with a treatment effect.
5. Simulate a double-auction order book with heterogeneous agents and measure spreads/price discovery.
6. Build a Shapley-value calculator for small cooperative games and check efficiency/symmetry axioms.

## Further reading

- [Rust `statrs` documentation](https://docs.rs/statrs/latest/statrs/)
- [Rust `polars` documentation](https://docs.rs/polars/latest/polars/)
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/)
- [Nobel Prize economic sciences educational resources](https://www.nobelprize.org/prizes/economic-sciences/)
- [NBER working papers (economics research)](https://www.nber.org/papers)
- [Rust `argmin` documentation](https://docs.rs/argmin/latest/argmin/)
