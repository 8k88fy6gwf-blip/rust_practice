# Economics, Game Theory & Mechanism Design — Active Recall Q&A Bank

Companion to [Primer 45 — Economics, Game Theory & Mechanism Design](../catalogue/primers/45_economics_game_theory_mechanism.md). Covers microeconomics, game theory, auctions, matching, econometrics/causality, and computational economics.

<details><summary>What is a Nash equilibrium?</summary>
A profile of strategies (possibly mixed) where no player can increase expected payoff by unilaterally changing strategy given others' strategies. It is a consistency condition, not necessarily efficient or unique.
</details>

<details><summary>Why do mixed strategies exist in equilibrium?</summary>
In games like matching pennies, randomization makes opponents indifferent between actions, so no one can exploit a predictable pattern. Mixed strategies form a fixed point of best-response correspondences (Nash's theorem).
</details>

<details><summary>What is a subgame-perfect equilibrium?</summary>
A strategy profile that is Nash in every subgame of an extensive-form game, eliminating non-credible threats via backward induction in finite perfect-information games.
</details>

<details><summary>What is the revelation principle?</summary>
Any outcome achievable by a mechanism can be achieved by a direct mechanism where agents truthfully report their types and incentive compatibility holds. It simplifies mechanism design analysis.
</details>

<details><summary>Why is truthful bidding a dominant strategy in a second-price (Vickrey) auction?</summary>
Winning is determined by others' bids; the winner pays the second-highest bid, so bidding your true value maximizes expected surplus regardless of others' bids (assuming private values and no collusion/budget constraints).
</details>

<details><summary>What is revenue equivalence in auctions?</summary>
Under standard independent private-value assumptions, symmetric risk-neutral bidders, and no reserve, many auction formats yield the same expected revenue to the seller.
</details>

<details><summary>What is the difference between adverse selection and moral hazard?</summary>
Adverse selection is hidden information before contracting (e.g., high-risk buyers seek insurance). Moral hazard is hidden action after contracting (e.g., reduced care once insured).
</details>

<details><summary>What is the difference between first-price and second-price auctions strategically?</summary>
Second-price auctions are truthful-dominant and easy to bid in. First-price auctions require shading bids below value, trading off win probability against surplus, and are revenue equivalent under standard symmetric assumptions.
</details>

<details><summary>Why can matching mechanisms face impossible combinations of properties?</summary>
Stability, strategy-proofness, and efficiency / distributional objectives can conflict; impossibility results (e.g., Roth, Gibbard-Satterthwaite) show no mechanism can satisfy all desirable axioms simultaneously in general settings.
</details>

<details><summary>What is the Shapley value?</summary>
A cooperative-game solution dividing total coalition value by each player's average marginal contribution over all possible joining orders; it satisfies efficiency, symmetry, dummy, and additivity axioms.
</details>

<details><summary>What is an externality and how can policy address it?</summary>
A cost/benefit imposed on third parties not reflected in market prices (pollution, congestion). Pigouvian taxes/subsidies, regulation, property rights (Coase), or tradable permits can internalize it, subject to information/equity issues.
</details>

<details><summary>What is an elasticity and how is it used?</summary>
Percentage change in quantity (or demand) for a 1% change in price/income; informs pricing, tax incidence, and market responses. Formula: `(%ΔQ)/(%ΔP)`.
</details>

<details><summary>Why is correlation not causation in econometrics?</summary>
Confounders can affect both treatment and outcome, and selection bias can correlate treatment with unobserved factors. Causal claims require design (RCTs, IV, DiD, RD) and assumptions that are testable/defensible.
</details>

<details><summary>What is difference-in-differences?</summary>
Compares change over time in a treated group to change over time in a control group, identifying treatment effect under parallel-trends and no-anticipation assumptions.
</details>

<details><summary>What is an instrumental variable?</summary>
A variable correlated with treatment but affecting outcome only through treatment (exclusion restriction). IV identifies causal effects when treatment is endogenous/confounded.
</details>

<details><summary>What is an A/B test and what are common pitfalls?</summary>
Randomized controlled experiment comparing variants. Pitfalls include peeking/optional stopping without correction, multiple testing, sample ratio mismatch, network effects, novelty effects, and metric gaming.
</details>

<details><summary>What is a double auction?</summary>
Buyers submit bids and sellers ask prices continuously or in rounds; trades occur when bid >= ask. It aggregates dispersed information into prices and is used in financial markets and market design experiments.
</details>

<details><summary>Why can prediction markets and voting mechanisms be manipulated?</summary>
Low liquidity, Sybil identities, collusion, manipulation by informed/wealthy actors, and flawed aggregation rules (e.g., plurality voting failing independence of irrelevant alternatives) can distort outcomes; cryptographic mechanisms reduce but don't eliminate incentives.
</details>

<details><summary>How should economics simulations handle uncertainty and reproducibility?</summary>
Use seeded RNGs, sensitivity analysis over parameters/priors, confidence intervals across runs, and keep code/data/model versions. Report effect sizes and avoid single-run policy claims.
</details>

<details><summary>Name Rust crates for computational economics.</summary>
`polars`/`arrow` for data, `statrs` for statistics, `nalgebra`/`ndarray` for linear algebra/optimization, `argmin` for calibration, `petgraph` for networks, and `rand_chacha`/`rayon` for reproducible simulations.
</details>
