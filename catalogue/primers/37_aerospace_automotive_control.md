# Primer 37: Aerospace, Automotive & Control Systems — Dynamics, Estimation, Guidance & Safety-Critical Software

> Rigid-body dynamics, PID/LQR/MPC, Kalman filtering, sensor fusion, ROS 2, functional safety standards (ISO 26262, DO-178C), and Rust for safety-critical and embedded systems.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Dynamics, kinematics, linear systems, PID/LQR/MPC | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 2 | State estimation, sensor fusion, SLAM/localization | [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 3 | Guidance, navigation, UAV/automotive architecture | [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md) |
| 4 | Safety standards, verification, HIL, Rust safety ecosystem | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

These systems combine messy physics, hard real-time constraints, and severe consequences of failure. **This primer is educational; do not deploy toy control, estimation, or autonomy code in aircraft, vehicles, or medical/industrial safety-critical systems without certified processes, hardware, and domain experts.**

## Dynamics and control design

Rigid-body dynamics in 3D combines mass, inertia tensor, forces/torques, and attitude kinematics (Euler angles, quaternions, rotation matrices) with Newton-Euler equations. Sensor frames, body frames, and world frames must be explicitly defined and transformed. Linearize nonlinear models around trim/operating points to get `x_{k+1} = A x_k + B u_k + w`, `y_k = C x_k + v`.

**PID control** reacts to proportional error, integral accumulated error, and derivative rate with anti-windup, derivative filtering, and saturation. It is robust and simple but limited for multivariable/coupled systems. **State-space LQR** (`ALG-99`) optimizes `sum x^T Q x + u^T R u` and solves the Riccati equation for feedback `u = -K x`. **Model Predictive Control** solves finite-horizon constrained optimization at each step, handles actuator limits and preview, and requires a fast QP solver plus feasibility/terminal constraints for stability. Gain scheduling and robust/H-infinity designs handle nonlinearity and uncertainty.

## Estimation, sensor fusion, and localization

Kalman filtering propagates mean and covariance through linear dynamics, corrects with sensor measurements, and tracks uncertainty. For nonlinear systems, **EKF** linearizes via Jacobians; **UKF** uses sigma points; **particle filters** represent multimodal distributions for non-Gaussian cases (e.g., global localization). Consistency matters: check NEES/NIS and covariance tuning, handle outliers with gating/robust losses.

Sensor fusion combines IMU (accelerometer/gyro), magnetometer, GNSS, wheel odometry, cameras, lidar, radar, and barometer with time synchronization and extrinsic calibration. Frame conventions and timestamps cause most integration bugs. SLAM builds maps while localizing using graph optimization (pose graph, bundle adjustment) or filtering; loop closure needs robust place recognition and outlier rejection.

Guidance/navigation: PID/pure-pursuit/Stanley for path following, LQR/MPC for trajectory tracking, A*/RRT*/lattice planners with kinodynamic constraints, and Dubins/Reeds-Shepp paths for fixed-wing vehicles. ArduPilot/PX4, MAVLink, ROS 2 (`ros2-rust`, `zenoh`) and DDS connect perception, planning, and control nodes; watch latency, jitter, and time sync across DDS participants.

```rust
// Discrete LQR-style feedback loop sketch (illustrative, no hardware API here).
fn step(x: [f64; 2], u: f64, dt: f64) -> [f64; 2] {
    // double integrator: x1' = x2, x2' = u
    [x[0] + x[1] * dt + 0.5 * u * dt * dt, x[1] + u * dt]
}
fn saturate(u: f64, limit: f64) -> f64 { u.clamp(-limit, limit) }
```

## Automotive and aerospace software standards

Automotive: **AUTOSAR** (Classic/Adaptive) defines layered software architecture, RTE, BSW, and service-oriented communication. **ISO 26262** (functional safety, ASIL A-D) mandates safety lifecycle, hazard analysis and risk assessment (HARA), safety goals/requirements, traceability, tool qualification, and verification. **ISO 21448 (SOTIF)** addresses performance limitations of perception/ADAS; cybersecurity follows ISO/SAE 21434. DO-178C (avionics) defines software levels A-E with objectives for requirements, design, code, verification, and configuration management; DO-330 tool qualification and DO-254 hardware supplements apply.

Rust in safety-critical contexts: memory safety eliminates many UB classes, but panics, allocation, integer overflow, FFI, and async runtime behavior must be controlled. Ferrocene is a qualified Rust toolchain (ISO 26262 / IEC 61508). Embedded stacks: `embedded-hal`, `rtic` (priority-ceiling real-time concurrency), `embassy` (async embedded), `cortex-m`/`riscv` PACs, `nalgebra` for linear algebra, `aerospace`/`ros2-rust`/`zenoh` ecosystem crates. MISRA-like coding standards, bounded execution, WCET analysis, and no-heap or static allocation strategies are common.

## Verification, validation, and safety cases

- **Model-in-the-loop, software-in-the-loop, hardware-in-the-loop (HIL)** testing with recorded real-world scenarios and fault injection.
- **Requirements traceability** from hazards to safety goals to technical requirements to tests; independent review and configuration management.
- **Fault detection/isolation:** plausibility monitors, sensor voting, timeouts, watchdog, safe-state transitions, and degraded modes.
- **Runtime assurance:** simplex safety monitors, reachability/control barrier certificates, and fallback controllers.
- **Testing:** deterministic simulation, formal verification of controllers (reachability), coverage at MC/DC level, timing/WCET tests, and security review of update/diagnostics channels.
- **Certification evidence:** tool qualification, coding standards, audit trails, problem reports, and documented deviations.

## Hands-on exercises

1. Design PID and LQR controllers for a double integrator in simulation; compare disturbance rejection and saturation handling.
2. Implement an EKF fusing IMU gyro/accelerometer and GNSS for a 2D vehicle; analyze NEES consistency.
3. Build constrained MPC with projected-gradient/QP for actuator limits and evaluate horizon effects.
4. Simulate pure pursuit and Stanley path tracking with curvature/speed limits.
5. Define a HARA for a toy automated braking feature and trace safety requirements to tests.
6. Create a HIL-style fault injection harness (sensor drop, stuck-at, delay) verifying safe-state entry.

## Further reading

- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [ROS 2 documentation](https://docs.ros.org/en/rolling/)
- [PX4 Autopilot documentation](https://docs.px4.io/main/en/)
- [MAVLink developer guide](https://mavlink.io/en/)
- [Ferrocene safety-qualified Rust toolchain](https://ferrocene.dev/)
- [Rust `rtic` documentation](https://rtic.rs/)
- [Rust `embassy` documentation](https://embassy.dev/)
