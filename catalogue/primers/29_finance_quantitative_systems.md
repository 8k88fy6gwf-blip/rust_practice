# Primer 29: Finance & Quantitative Systems — Market Microstructure, Derivatives & Risk Engineering

> A hands-on tour of how quantitative finance systems are built: order books and matching engines, fixed income, option pricing, portfolio construction, risk measurement, execution algorithms, and the Rust patterns that make low-latency financial software safe and testable.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Market structure, order books, matching engines | [Primer 22 — Networking](22_networking_crash_course.md), [Primer 24 — Operating Systems](24_operating_systems_internals.md) |
| 2 | Fixed income, derivatives, pricing models | `ALG-59`, `ALG-60`, `ALG-61` |
| 3 | Portfolio optimization, risk, execution | `ALG-62`, `ALG-63`, `ALG-64` |
| 4 | Low-latency engineering, backtesting hygiene, controls | [Primer 28 — Testing & Verification](28_testing_and_verification.md), [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md) |

Work through the primer in order, implement the three algorithm projects, then write a small deterministic replay/backtest harness. **This primer is educational only and is not financial advice; toy pricing, risk, or matching code must not be used for live trading without independent validation, risk limits, compliance review, and operational controls.**

## Market microstructure and matching engines

A limit order book (LOB) stores resting bids and asks by price level in priority order. Price-time priority means the best price trades first and, at the same price, the earliest order trades first. Core event types are `New`, `Cancel`, `Replace`, and `Trade`; each mutates book state deterministically and emits market-data events.

Key metrics: bid-ask spread, mid-price, microprice, order-book imbalance, depth, and queue position. Latency matters less than **deterministic state** and **no data races**: one sequencer thread owns the book, market data is published through a lock-free ring buffer or bounded channel, and every downstream consumer sees the same total order. Sequence numbers, gap detection, and snapshot-plus-incremental recovery are mandatory for market data feeds.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Order { id: u64, qty: u32 }

#[derive(Default)]
struct Book {
    bids: BTreeMap<u64, Vec<Order>>, // key: price ticks (descending iteration)
    asks: BTreeMap<u64, Vec<Order>>,
}

impl Book {
    fn best_bid(&self) -> Option<u64> { self.bids.keys().next_back().copied() }
    fn best_ask(&self) -> Option<u64> { self.asks.keys().next().copied() }
    fn crossed(&self) -> bool {
        matches!((self.best_bid(), self.best_ask()), (Some(b), Some(a)) if b >= a)
    }
}
```

Real engines must define tie-breaking, self-trade prevention, auction behavior, throttling, and kill switches. Use fixed-point integer prices (`i64` ticks) rather than `f64` for book keys so equality and ordering are exact. Keep hot paths allocation-free after warm-up; `BTreeMap` is a readable baseline, while production books use arrays of price levels and intrusive queues.

## Fixed income and yield curves

Bond prices are present values of cash flows:
`P = sum_k C_k * df(t_k)`, where discount factors `df(t) = exp(-r(t) * t)` for continuous compounding. Par swaps pay a fixed coupon `c` and receive floating; at par, the fixed leg equals the floating leg:
`1 - df(T) = c * sum_{k=1..n} df(t_k)`.

Bootstrapping extracts zero rates from deposits, bonds, and swaps pillar by pillar. Interpolation choices (log-linear discount, monotone convex, cubic splines) materially change forward rates and hedges. Always reprice instruments after calibration, check monotonic discount factors, and stress parallel and slope twists. `ALG-61` implements bootstrapping plus Nelson-Siegel-Svensson fitting.

## Derivatives pricing

The Black-Scholes-Merton model for a European option with spot `S`, strike `K`, rate `r`, dividend yield `q`, volatility `sigma`, and maturity `T` uses:
`d1 = (ln(S/K) + (r - q + sigma^2/2)T) / (sigma sqrt(T))`, `d2 = d1 - sigma sqrt(T)`,
`Call = S e^{-qT} N(d1) - K e^{-rT} N(d2)`, and put-call parity `C - P = S e^{-qT} - K e^{-rT}`.

Greeks (delta, gamma, vega, theta, rho) are sensitivities; verify them with finite differences. American options require early-exercise logic: binomial CRR and trinomial lattices (`ALG-60`) or Longstaff-Schwartz least-squares Monte Carlo. Implied volatility is solved by bracketing and bisection/Newton; guard against prices below intrinsic value or above no-arbitrage bounds. Stochastic volatility, local volatility, and interest-rate models are substantial calibration problems; validate against Monte Carlo and convergence in time steps.

## Portfolio optimization and risk

Mean-variance optimization minimizes `w^T Sigma w` subject to `sum(w)=1` and optional `mu^T w >= target` or long-only `w >= 0`. With no constraints the minimum-variance weights are `Sigma^{-1} 1 / (1^T Sigma^{-1} 1)`, and the tangency portfolio solves `Sigma^{-1} (mu - r_f 1)`. Long-only constraints require a QP or projected gradient with simplex projection (`ALG-62`). Risk parity equalizes risk contributions `w_i (Sigma w)_i / (w^T Sigma w)`.

Risk measurement: Value-at-Risk (VaR) is a loss quantile; Expected Shortfall (ES/CVaR) is the average loss beyond VaR and is coherent (`ES >= VaR`). Historical simulation uses empirical return quantiles; parametric normal VaR uses `z_{1-alpha}`; EWMA and GARCH(1,1) model time-varying volatility (`ALG-63`). Backtest with Kupiec/Christoffersen tests, but remember model risk, fat tails, liquidity horizons, and regime shifts.

## Execution, backtesting, and production engineering

Almgren-Chriss optimal execution trades off expected implementation cost against variance: temporary impact costs `eta * sum (n_j/tau)^2 * tau`, permanent impact costs `0.5 * gamma * X^2`, and risk aversion `lambda` yields a sinh-shaped inventory trajectory (`ALG-64`). When `lambda -> 0`, the solution approaches TWAP.

A credible backtest avoids look-ahead bias, uses point-in-time universe/survivorship-bias-free data, models fees/slippage/borrow, handles corporate actions, and replays microstructure events with the same code path as live logic. Store immutable raw events; make strategy decisions pure functions of visible state; use seeded deterministic simulations for regression tests.

Low-latency Rust practices: fixed-point prices, `Decimal`/scaled integers for accounting, arenas and bounded queues, `no_std`-friendly hot kernels, jemalloc/region allocators, CPU affinity, and careful `unsafe`/atomics. Use `cargo bench`, `criterion`, and deterministic in-process simulators. Never hold a `Mutex` across I/O; avoid panics in order paths; define explicit sequence numbers and reconciliation with exchanges/brokers.

## Rust ecosystem & crates

| Crate / project | Role |
|---|---|
| `rust_decimal` | Fixed-precision decimal arithmetic for prices and accounting |
| `ordered-float` | Wrapper types when float keys are unavoidable |
| `ndarray` / `nalgebra` | Dense linear algebra for analytics and optimization |
| `hftbacktest` / custom simulators | Order-book replay and execution research frameworks |
| `crossbeam` / `flume` | Lock-free and bounded MPMC channels for market data |
| `tokio` / `tungstenite` | Async exchange connectivity and WebSocket feeds |
| `serde` / `bincode` / `prost` | Fast serialization for events and FIX/Protobuf gateways |
| `statrs` | Distributions and quantile functions (validate numerical accuracy) |

## Production concerns, testing, and verification

- **Safety and regulation:** segregate duties, enforce pre-trade risk limits, maintain audit logs, reconcile positions daily, and test disaster recovery. Notify compliance for any order-routing or client-money functionality.
- **Testing:** unit-test pricing identities (put-call parity, boundary limits), property-test no crossed book states, and compare tree/Monte Carlo/PDE prices under refinement.
- **Numerical hygiene:** use tolerance-based comparisons, avoid catastrophic cancellation, and document compounding/day-count conventions (ACT/360, ACT/365F, 30/360).
- **Determinism:** seed every RNG, log model/config versions, and make replay reproducible bit-for-bit where possible.

## Hands-on exercises

1. Implement a limit order book with price-time priority and deterministic `New/Cancel/Replace`, then fuzz it against a naive list model.
2. Replay a synthetic ITCH-like event stream and compute spread, imbalance, and queue position statistics.
3. Bootstrap a multi-curve yield curve and reprice swaps; stress-test forward rates under interpolation choices.
4. Price American puts with CRR, trinomial, and Longstaff-Schwartz; compare early-exercise premiums.
5. Build a long-only max-Sharpe portfolio and a VaR/ES backtest with rolling windows and transaction costs.
6. Implement Almgren-Chriss across risk-aversion levels and plot the cost/variance frontier.

## Further reading

- [QuantLib documentation](https://www.quantlib.org/)
- [BIS Basel Framework — FRTB market risk](https://www.bis.org/bcbs/publ/d424.htm)
- [Rust `rust_decimal` documentation](https://docs.rs/rust_decimal/latest/rust_decimal/)
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/)
