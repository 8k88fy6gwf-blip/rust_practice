# Operations Research, Supply Chain & Logistics — Active Recall Q&A Bank

Companion to [Primer 49 — Operations Research, Supply Chain & Logistics](../catalogue/primers/49_operations_research_supply_chain.md). Drill optimization models, network flow, scheduling/routing, inventory, queueing, and OR software practice.

<details><summary>What are the standard components of an optimization model?</summary>
Decision variables, objective function, constraints, parameters/data, and assumptions. The model must balance fidelity, solvability, and interpretability.
</details>

<details><summary>What is the difference between LP, MIP, and convex optimization?</summary>
LP has linear objective/constraints and continuous variables; MIP adds integer/binary variables (nonconvex, solved by branch-and-cut); convex nonlinear optimization has convex objective/feasible set and local optima are global.
</details>

<details><summary>What are dual variables and shadow prices?</summary>
They are marginal values of relaxing each constraint (sensitivity of optimal objective to RHS changes); they support pricing, capacity valuation, and optimality certificates (complementary slackness).
</details>

<details><summary>Why is a tight LP relaxation important in MIP?</summary>
It strengthens lower bounds (for minimization), pruning branch-and-bound nodes early. Better formulations, valid inequalities, and symmetry breaking can reduce solve time by orders of magnitude.
</details>

<details><summary>What is branch-and-bound?</summary>
An exact search that partitions the feasible space; each node solves a relaxation for a bound, prunes nodes worse than the incumbent, and branches on fractional/infeasible decisions until optimality is proved.
</details>

<details><summary>What is the min-cost flow problem?</summary>
Routing flow through a capacitated network from sources to sinks minimizing total cost, subject to flow conservation. It is totally unimodular, so LP relaxations yield integral solutions with integer data.
</details>

<details><summary>What is vehicle routing (VRP) and why is it hard?</summary>
Assigning routes to vehicles to visit customers with capacity/time-window constraints at minimum cost; NP-hard. Heuristics (savings, local search, metaheuristics) scale, while exact methods work for small instances.
</details>

<details><summary>What is the newsvendor critical fractile?</summary>
For order quantity q with unit cost c, price p, salvage s, optimal service level `P(D <= q*) = (p - c)/(p - s)`. It balances underage and overage costs under demand uncertainty.
</details>

<details><summary>How is safety stock computed with variable demand and lead time?</summary>
`SS = z * sqrt(L * sigma_d^2 + d^2 * sigma_L^2)` under independent demand/lead-time variability and a target service level z; correlations require covariance-aware formulas.
</details>

<details><summary>What causes the bullwhip effect?</summary>
Demand forecast updates, order batching, price promotions, rationing/shortage gaming, and long lead times amplify demand variability upstream in supply chains.
</details>

<details><summary>State Little's law and its assumptions.</summary>
`L = lambda * W` (average number in system = arrival rate × average time in system) for a stable system in steady state; very general if averages are defined appropriately.
</details>

<details><summary>Why does latency grow nonlinearly near full utilization?</summary>
Queueing variability causes wait time to rise sharply as utilization approaches 1 (e.g., M/M/1 wait ~rho/(1-rho)); capacity planning needs buffers or demand shaping at high load.
</details>

<details><summary>What is discrete-event simulation and how do you ensure reproducibility?</summary>
A simulation advancing a clock between events in a priority queue, modeling resources/queues/state transitions. Reproducibility requires seeded RNG streams, recorded model configs, and deterministic tie-breaking.
</details>

<details><summary>Why must OR models be validated before operational deployment?</summary>
Data errors, wrong assumptions, or constraints omitted from the model can produce harmful schedules/allocations. Use feasibility checks, sensitivity analysis, shadow mode, audits, and human override.
</details>

<details><summary>Name Rust crates used for OR and logistics modeling.</summary>
`good_lp` (LP/MIP modeling), solver bindings (HiGHS/CBC via FFI), `petgraph` (networks), `argmin` (nonlinear optimization), `polars` (data), and `rand_chacha`/`rayon` (simulation/local search).
</details>
