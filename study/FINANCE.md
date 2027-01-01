# Finance & Quantitative Systems — Active Recall Q&A Bank

Companion to [Primer 29 — Finance & Quantitative Systems](../catalogue/primers/29_finance_quantitative_systems.md). Drill market microstructure, derivatives, portfolio/risk math, execution, and production safety in Rust.

<details><summary>Why should order-book prices be stored as integer ticks instead of f64?</summary>
Integer ticks make price equality, ordering, and level aggregation exact. Floating-point prices can produce `0.1 + 0.2 != 0.3` style mismatches, unstable BTreeMap keys, and inconsistent PnL/accounting rounding across systems.
</details>

<details><summary>What is price-time priority in a limit order book?</summary>
Orders at a better price execute first; among orders at the same price, the earliest-submitted order executes first. This defines deterministic queue position and matching behavior.
</details>

<details><summary>What is the difference between a sequencer and lock-free consumers in market-data architecture?</summary>
A single sequencer thread serializes all book mutations and publishes ordered events. Consumers read immutable events from a ring buffer or channel, eliminating data races and ensuring every strategy sees the same total order.
</details>

<details><summary>Why are sequence numbers and snapshot recovery mandatory for exchange feeds?</summary>
UDP/feed gaps and reconnects lose messages; sequence numbers let consumers detect gaps and rebuild state from a snapshot plus subsequent incremental messages. Without recovery, the local book silently diverges from the exchange.
</details>

<details><summary>Write the continuous-compounding discount factor and its inverse zero rate.</summary>
`df(t) = exp(-r(t) * t)`; therefore `r(t) = -ln(df(t)) / t`. Log-linear interpolation of discount factors avoids negative prices and yields smoother forward curves.
</details>

<details><summary>What is the par condition for a fixed-for-floating swap?</summary>
With unit notional and annual fixed coupons `c`, par requires the fixed leg to equal the floating leg: `c * sum_{k=1..n} df(t_k) + df(T) = 1`, equivalently `c = (1 - df(T)) / sum df(t_k)`.
</details>

<details><summary>Why can interpolation choice change hedge ratios even when all pillar par swaps reprice exactly?</summary>
Interpolation determines discount factors between pillars, which determine forward rates and sensitivities to non-pillar maturities. Two curves agreeing on pillars can have different forwards and key-rate DV01s.
</details>

<details><summary>State the Black-Scholes call and put formula with continuous dividend yield q.</summary>
`d1 = (ln(S/K) + (r - q + 0.5 sigma^2)T)/(sigma sqrt(T))`, `d2 = d1 - sigma sqrt(T)`; `Call = S e^{-qT} N(d1) - K e^{-rT} N(d2)`; `Put = K e^{-rT} N(-d2) - S e^{-qT} N(-d1)`.
</details>

<details><summary>What is put-call parity with dividends, and why is it a good test?</summary>
`C - P = S e^{-qT} - K e^{-rT}`. It follows from no-arbitrage and holds independently of volatility, so any violation indicates a bug in pricing, discounting, or dividend handling.
</details>

<details><summary>Why do American puts often have an early-exercise premium while non-dividend American calls do not?</summary>
A put can be exercised early to receive strike cash sooner and avoid downside/interest effects; a non-dividend call's downside is bounded by the strike present value, so waiting retains optionality value.
</details>

<details><summary>How do binomial and trinomial trees enforce early exercise?</summary>
At every node during backward induction, value is `max(continuation_value, intrinsic_value)`. The intrinsic term captures immediate exercise; the continuation term is the discounted risk-neutral expectation.
</details>

<details><summary>Why must trinomial probabilities match both drift and variance?</summary>
A trinomial lattice has three transitions; matching only variance gives the wrong forward price. Setting `pu - pd = mu*dt/h` and `pu + pd` from variance ensures risk-neutral drift and correct log-volatility diffusion.
</details>

<details><summary>How is implied volatility solved, and what can cause failures?</summary>
Use monotonicity of option price in volatility: bracket `[lo, hi]` where prices straddle the market price, then bisection or Newton. Failures occur for prices below intrinsic value, above no-arbitrage bounds, or at expiry.
</details>

<details><summary>Give the unconstrained minimum-variance portfolio formula.</summary>
`w = Sigma^{-1} 1 / (1^T Sigma^{-1} 1)`, where `Sigma` is the asset covariance matrix. Long-only constraints require quadratic programming or projected gradient onto the simplex.
</details>

<details><summary>What are the two main approaches to enforcing long-only weights in portfolio optimization?</summary>
Projected gradient descent (after each step project weights onto the probability simplex) or a dedicated QP/active-set/interior-point solver with `w >= 0`, `sum w = 1`.
</details>

<details><summary>What does risk parity equalize, and what fixed-point iteration computes it?</summary>
It equalizes risk contributions `RC_i = w_i (Sigma w)_i / (w^T Sigma w)`. A simple fixed point updates `w_i <- 1/(Sigma w)_i` and renormalizes until convergence.
</details>

<details><summary>Define VaR and Expected Shortfall and explain coherence.</summary>
At confidence `1 - alpha`, VaR is the `1 - alpha` quantile of the loss distribution; ES is the average loss in the worst `alpha` tail. ES satisfies coherence (including subadditivity) whereas VaR can fail subadditivity.
</details>

<details><summary>How does EWMA volatility differ from a GARCH(1,1) model?</summary>
EWMA uses a fixed decay `sigma_t^2 = lambda sigma_{t-1}^2 + (1-lambda) r_{t-1}^2`. GARCH(1,1) adds mean reversion and a long-run term: `sigma_t^2 = omega + alpha r_{t-1}^2 + beta sigma_{t-1}^2`.
</details>

<details><summary>What is the Almgren-Chriss TWAP limit?</summary>
As risk aversion `lambda -> 0`, the optimal execution trajectory coefficient `kappa = sqrt(lambda sigma^2 / eta)` vanishes and the sinh trajectory approaches a constant-rate linear liquidation, i.e. TWAP.
</details>

<details><summary>Name three common backtesting biases and how to avoid them.</summary>
Look-ahead bias (only use point-in-time data), survivorship bias (include delisted/failed assets), and transaction-cost/impact bias (model realistic fees, spreads, and slippage). Replay event-by-event with the same code path as live decisions.
</details>

<details><summary>Why should trading code avoid panics and holding locks across I/O?</summary>
A panic in an order path can strand orders or positions; holding a mutex during network I/O blocks market-data consumers and creates nondeterministic latency. Use explicit results, kill switches, and single-owner or lock-free designs.
</details>

<details><summary>What regulatory/operational controls apply to production trading software?</summary>
Pre-trade risk limits, kill switches, segregation of duties, immutable audit logs, reconciliation, disaster recovery, model validation, and compliance review. Educational pricing/risk code is not suitable for live trading without these controls.
</details>
