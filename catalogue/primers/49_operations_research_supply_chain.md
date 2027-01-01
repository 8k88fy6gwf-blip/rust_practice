# Primer 49: Operations Research, Supply Chain & Logistics — Optimization Under Constraints

> Linear/integer/convex optimization, scheduling, routing, inventory, queueing, supply-chain planning, simulation, and decision-support tooling in Rust.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Optimization modeling, LP/MIP, convexity, duality | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 2 | Scheduling, routing, assignment, packing, network flow | `ALG-17`, `ALG-36`, `ALG-48`, `ALG-100`, `ALG-139` |
| 3 | Inventory, forecasting, queueing, supply-chain dynamics | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 4 | Simulation, verification, uncertainty, Rust optimization tooling | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Operations research (OR) turns real decisions into mathematical models and solves them with algorithms that respect constraints. Always validate assumptions, data quality, sensitivity, and edge cases: an optimal solution to the wrong model is harmful.

## Optimization modeling

Decision modeling steps: define decisions, objective, constraints, parameters, and uncertainty. Common classes:
- **Linear programming (LP)**: `min c^T x` s.t. `Ax <= b`, `x >= 0`; simplex and interior-point methods; dual variables give marginal prices/sensitivity.
- **Mixed-integer programming (MIP)**: integrality/binary logical decisions; branch-and-bound, cutting planes, branch-and-cut, warm starts; good formulations (tight LP relaxation) matter more than solver speed boosts.
- **Convex/nonlinear optimization**: convexity guarantees local=global optima; gradient, Newton, interior-point, alternating minimization; nonconvex problems need global search/heuristics plus bounds.
- **Constraint programming/SAT** for combinatorial feasibility; **dynamic programming** for sequential decisions.

Avoid Big-M pitfalls, symmetry, numerical scaling issues, and unvalidated data. Check infeasibility/unboundedness, solution feasibility against constraints, objective bounds, and sensitivity to parameter error. Produce human-auditable explanations and monitored deployable policies rather than opaque black-box decisions.

## Classic OR problems and algorithms

- **Network flow/transportation/assignment**: max flow, min-cost flow, transportation simplex, Hungarian algorithm; dual potentials and min-cut certificates.
- **Shortest paths/routing**: Dijkstra/A*, Floyd-Warshall, vehicle routing (VRP) with capacity/time windows; savings heuristics, local search (2-opt/3-opt/ruin-and-recreate), and exact branch-and-price for small instances.
- **Scheduling**: single/multi-machine scheduling, job shop, flow shop, shift rostering; dispatching rules, branch-and-bound, local search, CP-SAT; Giffler-Thompson/Giffler active schedules.
- **Packing/cutting stock**: bin packing, knapsack, cutting stock column generation; LP lower bounds vs heuristics.
- **Facility location/network design**: p-median, uncapacitated facility location, Steiner tree; MILP and approximation algorithms.

## Supply chain and inventory

Inventory dynamics: demand forecasting, lead times, reorder points, safety stock (`z * sqrt(L*sigma_d^2 + d^2*sigma_L^2)`), EOQ, newsvendor critical fractile, multi-echelon inventory, and the **bullwhip effect** from demand signaling/batching/rationing. Optimization balances holding/ordering/stockout/transportation costs under service-level constraints.

Production planning includes lot sizing, capacity planning, MRP/ERP integration, make-vs-buy, and supplier selection. Sustainability adds carbon/energy objectives, circularity, and social constraints. Disruptions/risk require scenario planning, dual sourcing, and resilience metrics.

## Queueing, simulation, and decision support

Queueing theory: Little's law (`L = lambda W`), M/M/1, M/M/c, utilization/latency curves, priority queues, and variability effects (Kingman approximation). Service systems (hospitals, call centers, ports) use staffing/scheduling models plus simulation for complex networks.

Discrete-event simulation (DES): event queue, clock advancement, state transitions, resource contention, batching, and random arrivals/service times with reproducible seeds; validate against historical data and use warm-up/termination analysis. System dynamics models aggregate stocks/flows/feedback loops for strategic scenarios; verify with sensitivity and calibration.

Decision support software must be reproducible, auditable, and integrated with human workflows. Show assumptions, uncertainty ranges, and scenario comparisons; avoid optimizing a single brittle metric.

## Rust ecosystem & crates

| Crate / tool | Use |
|---|---|
| `good_lp` | Modeling LP/MIP with multiple solver backends (verify feature setup) |
| `highs` bindings / `coin_cbc` | Open-source MILP solvers via FFI |
| `argmin` / `nalgebra` | Nonlinear optimization and linear algebra |
| `petgraph` | Network flow/routing graph modeling |
| `polars` / `arrow` | Demand and operations data analytics |
| `rand_chacha` / `rayon` | Reproducible simulation and local search parallelism |
| `criterion` | Benchmarking heuristics and solver pipelines |

For learning, implement algorithms in pure `std` (LP simplex, Hungarian, max-flow, branch-and-bound, dynamic programming, local search) and use production solvers only after understanding formulations and certificates. Isolate FFI to solvers, validate solver status codes, and record solver logs/version.

## Verification and responsible use

- Property tests: feasibility, objective recomputation, bound checks, conservation of flow/inventory, deterministic seeds.
- Compare heuristics against exact solvers on small instances and verify lower/upper bounds or duality certificates.
- Sensitivity analysis and stress tests for demand spikes, supplier failures, and cost changes.
- Run shadow mode before operational deployment; include human override and explainability. Labor/route scheduling affects workers—consider fairness, safety, and legal work rules.

## Hands-on exercises

1. Model and solve a multi-period production/inventory LP with capacity and demand constraints.
2. Implement simplex/Hungarian or min-cost flow solver and verify duality certificates.
3. Build a VRP solver with savings + 2-opt and compare to exact solutions on small instances.
4. Simulate a queue with variable arrivals/service and validate Little's law empirically.
5. Solve a job-shop or rostering instance via branch-and-bound/MIP and benchmark.
6. Create a newsvendor/safety-stock model with stochastic demand and evaluate service levels.

## Further reading

- [Rust `good_lp` documentation](https://docs.rs/good_lp/latest/good_lp/)
- [Rust `petgraph` documentation](https://docs.rs/petgraph/latest/petgraph/)
- [Rust `argmin` documentation](https://docs.rs/argmin/latest/argmin/)
- [Rust `polars` documentation](https://docs.rs/polars/latest/polars/)
- [INFORMS — operations research resources](https://www.informs.org/)
- [MIT OpenCourseWare — optimization and operations research courses](https://ocw.mit.edu/search/?q=operations+research)
- [Rust `criterion` documentation](https://docs.rs/criterion/latest/criterion/)
