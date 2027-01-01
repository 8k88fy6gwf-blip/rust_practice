# Aerospace, Automotive & Control Systems — Active Recall Q&A Bank

Companion to [Primer 37 — Aerospace, Automotive & Control Systems](../catalogue/primers/37_aerospace_automotive_control.md). Drill dynamics, control design, estimation, ROS 2/UAV integration, safety standards, and embedded Rust.

<details><summary>What is the difference between PID and LQR control?</summary>
PID is an output-error feedback law tuned for simplicity and robustness. LQR is optimal state feedback minimizing a quadratic cost `sum x^T Q x + u^T R u` and requires state-space dynamics and state knowledge/estimation.
</details>

<details><summary>How does integral action and anti-windup work in PID?</summary>
The integral term removes steady-state error by accumulating error. Anti-windup prevents accumulation when actuator saturation occurs, using clamping, conditional integration, or back-calculation.
</details>

<details><summary>What is the discrete Riccati equation used for?</summary>
It gives the optimal LQR cost-to-go matrix P, which yields the feedback gain `K = (R + B^T P B)^-1 B^T P A`. Solving it is the core of linear-quadratic optimal control.
</details>

<details><summary>What are the main advantages of MPC over LQR?</summary>
MPC handles state/control constraints, preview/reference trajectories, and multi-variable coupling over a finite horizon via online optimization, at the cost of online computation and feasibility concerns.
</details>

<details><summary>Why is a terminal cost or terminal constraint important in MPC stability?</summary>
Without sufficient terminal cost/constraints the receding-horizon controller may lack recursive feasibility and stability guarantees. Using the LQR Riccati solution as terminal cost approximates the infinite-horizon value function.
</details>

<details><summary>What is the difference between EKF, UKF, and particle filters?</summary>
EKF linearizes nonlinear dynamics/measurements and tracks Gaussian covariance; UKF propagates sigma points to capture higher-order nonlinearity without Jacobians; particle filters represent arbitrary/multimodal distributions with weighted samples.
</details>

<details><summary>What does covariance consistency mean in Kalman filtering?</summary>
The filter's estimated uncertainty should be statistically calibrated: normalized estimation error squared (NEES) averages near state dimension, and innovation NIS matches chi-squared expectations. Overconfident covariance causes divergence and tune failures.
</details>

<details><summary>Why is time synchronization critical in sensor fusion?</summary>
Measurements with different timestamps must be propagated to a common time before fusion; otherwise motion appears as sensor disagreement, corrupting calibration and covariance gating.
</details>

<details><summary>What is sensor extrinsic vs intrinsic calibration?</summary>
Intrinsics model the sensor itself (lens distortion, focal lengths, IMU biases/scale); extrinsics describe the rigid transform and time offset between sensor frames. Both need accurate calibration for fusion.
</details>

<details><summary>What is SLAM loop closure and why is robust outlier rejection needed?</summary>
Loop closure detects revisiting previously mapped places and adds a constraint to correct drift. False matches corrupt the entire map, so place recognition needs geometric verification and robust optimization (e.g., RANSAC/Huber).
</details>

<details><summary>What is the difference between path planning and trajectory tracking?</summary>
Planning produces a collision-free geometric/kino-dynamic path or trajectory satisfying constraints; tracking computes controls to follow it closely (pure pursuit, Stanley, LQR/MPC).
</details>

<details><summary>What is a control barrier function (CBF)?</summary>
A CBF defines a forward-invariant safe set; enforcing `L_f h + L_g h u + alpha(h) >= 0` keeps the system within safety limits, often combined with nominal controllers as a safety filter.
</details>

<details><summary>What is ROS 2 and how do nodes communicate?</summary>
ROS 2 is a robotics middleware using DDS for pub/sub topics plus services/actions, with lifecycle nodes, parameters, TF transforms, and tooling. Nodes exchange typed messages over a distributed network.
</details>

<details><summary>What is MAVLink used for?</summary>
A lightweight binary protocol for UAV/drone telemetry, commands, mission upload, and parameter exchange between autopilots (PX4/ArduPilot) and ground control stations/companion computers.
</details>

<details><summary>What does ISO 26262 define?</summary>
The automotive functional-safety standard: safety management, HARA, ASIL classification A-D, safety goals/requirements, system/hardware/software development, verification, tool confidence, and production/maintenance phases.
</details>

<details><summary>What is DO-178C and what does software level A require?</summary>
The avionics software standard covering planning, development, verification, configuration management, and QA. Level A (catastrophic failure conditions) requires the most rigorous objectives, independence, and MC/DC structural coverage.
</details>

<details><summary>What is SOTIF and why was it needed alongside ISO 26262?</summary>
ISO 21448 addresses safety of intended functionality (SOTIF), especially performance limitations of perception/ADAS under complex real-world conditions not caused by hardware/software malfunctions.
</details>

<details><summary>What are HIL tests and why are they important?</summary>
Hardware-in-the-loop tests run the real controller hardware connected to a real-time plant simulator, injecting realistic sensor signals and faults to validate timing, interfaces, and safety behavior before field deployment.
</details>

<details><summary>What Rust features and crates help safety-critical embedded control?</summary>
Memory safety by default, `no_std`, static allocation, `embedded-hal`, `rtic` for deterministic priority-based concurrency, `embassy` async embedded, `cortex-m`/`riscv` support, and qualified toolchains like Ferrocene. Panics/overflow/FFI/allocation still need explicit control.
</details>

<details><summary>What constitutes a credible safety case?</summary>
Traceable evidence that hazards are identified, safety goals/requirements are complete and validated, architecture/design satisfy them, verification (analysis, tests, formal, HIL) meets objectives, tools are qualified, and configuration/change management preserves integrity.
</details>
