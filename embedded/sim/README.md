# `embedded_sim` — Host Simulation & Algorithm Lab

A Rust library (std by default, `no_std` core with the `libm` feature) that models the control, kinematics, filtering, transforms, planning, and closed-loop simulation used in the embedded Rust & robotics section. Use it on your laptop before flashing hardware; the core math ports directly to `#![no_std]` firmware.

```bash
cd embedded/sim
cargo test          # all module tests
cargo doc --open    # API docs
```

## Modules

| Module | Contents | Maps to |
|---|---|---|
| [`pid`](src/pid.rs) | `Pid`, `PidConfig`: derivative-on-measurement, derivative low-pass, output/integral clamps, conditional-integration anti-windup, invalid-dt/NaN guards | Motor velocity/position loops, attitude control, line follower |
| [`kinematics`](src/kinematics.rs) | `Pose2D`, `wrap_to_pi`, `DifferentialDrive` (forward/inverse, curvature-preserving clamping, ticks↔meters, exact-arc integration), `Ackermann` bicycle model | Base controller, wheel odometry, `cmd_vel` → wheel speeds |
| [`odometry`](src/odometry.rs) | `Odometry`: pose integration from ticks, wheel distances, or velocities | Encoder odometry on MCU/ROS base node |
| [`filters`](src/filters.rs) | `LowPass`, `MovingAverage<N>` (no alloc), `ComplementaryFilter` (gyro+accel), `KalmanFilter1D`, `Ukf1D` (scalar nonlinear unscented KF) | IMU attitude, battery/current smoothing, sensor noise, nonlinear sensors |
| [`transform`](src/transform.rs) | `Vec3`, `Quat` (axis-angle, ZYX Euler, Hamilton multiply, rotate, inverse, slerp), conventions documented | IMU orientation, arm/robot frames, TF-like transforms |
| [`profile`](src/profile.rs) | `TrapezoidalProfile` and jerk-limited `SCurveProfile` (7-phase rest-to-rest, peak velocity via bisection, position/velocity/acceleration samples) | Stepper/servo/arm trajectories, smooth velocity setpoints |
| [`pure_pursuit`](src/pure_pursuit.rs) | `PurePursuit`, `select_lookahead`: robot-frame target, curvature `2y/d²`, angular velocity, polyline lookahead | Local path follower |
| [`arm`](src/arm.rs) | `TwoLinkArm` (analytic FK/IK, Jacobian, velocity), `ThreeLinkArm` (Jacobian + damped least-squares numerical IK) | Robot arm kinematics/IK |
| [`noise`](src/noise.rs) | `Lcg` RNG, Gaussian noise, `NoisyEncoder` (quantization/slip), `ImuNoiseModel` (bias walk + white noise) | Realistic sensor simulation/fault injection |
| [`ekf`](src/ekf.rs) | `PoseEkf`: 3-state `[x,y,theta]` EKF with differential-drive prediction, position/yaw updates, wrapped innovations | State estimation/fusion on robot |
| [`particle_filter`](src/particle_filter.rs) (host) | `ParticleFilter2D` with range landmarks, systematic resampling, ESS, circular-mean pose | Monte Carlo localization |
| [`planning`](src/planning.rs) (host) | `GridMap` + A* (8-connected, no corner cutting), `CircleObstacle`, `rrt_plan` (deterministic RRT), `rrt_star_plan` (RRT* with choose-parent/rewiring), `path_length` | Path planning labs/Nav2 concepts |
| [`robot`](src/robot.rs) (host) | `MotorPlant`, `RobotConfig`, `DiffDriveRobot`, `simulate_path_follow`: two motor plants + wheel velocity PIDs + odometry + pure pursuit | End-to-end firmware control loop model |
| [`math`](src/math.rs) | `std`/`libm` float shim used by `no_std` core modules | No_std portability layer |

## Quick example: closed-loop wheel velocity tracking

```rust
use embedded_sim::robot::{DiffDriveRobot, RobotConfig};

let mut robot = DiffDriveRobot::new(RobotConfig::default());
for _ in 0..1000 {
    robot.step(0.5, 0.0); // command 0.5 m/s straight, 0 rad/s
}
let (v, omega) = robot.body_twist();
assert!((v - 0.5).abs() < 0.05);
assert!(omega.abs() < 0.05);
let pose = robot.pose();
println!("pose: x={:.2} y={:.2} theta={:.2}", pose.x, pose.y, pose.theta);
```

## Quick example: path following

```rust
use embedded_sim::kinematics::Pose2D;
use embedded_sim::robot::{simulate_path_follow, RobotConfig};

let path = [(0.0, 0.0), (2.0, 0.0), (4.0, 1.0), (6.0, 1.0)];
let report = simulate_path_follow(
    Pose2D::default(),
    &path,
    RobotConfig::default(),
    0.5,   // cruise speed m/s
    0.1,   // arrival tolerance m
    6000,  // max steps
);
assert!(report.completed);
println!("steps={} elapsed={:.2}s final_err={:.3}m",
    report.steps, report.elapsed_s, report.final_distance_to_goal);
```

## Porting to firmware (`no_std`)

- Keep math in pure modules (`pid`, `kinematics`, `filters`, `profile`, `pure_pursuit`); no heap allocation in those modules.
- Replace `f32::sin/cos/sqrt/tan/atan2` with `libm`/`micromath` or lookup tables on targets where `core` lacks float intrinsics; verify accuracy against host tests.
- Prefer `f32` on FPU MCUs; consider fixed-point on Cortex-M0+/M0; wrap sensor inputs and validate `is_finite()` before math (the sim guards these paths so you see the intended behavior).
- Add fixed-capacity buffers/`heapless` for telemetry/commands; call the same functions from your firmware task/ISR and compare against host simulation logs.

## `no_std` / firmware use

The core modules (`math`, `pid`, `kinematics`, `odometry`, `filters`, `transform`, `profile`, `pure_pursuit`, `arm`, `ekf`, `noise`) are `no_std`-compatible and use fixed buffers/no allocation. Host-only modules (`robot`, `planning`, `particle_filter`) use `Vec` and are gated behind the default `std` feature.

```toml
# In firmware Cargo.toml:
embedded_sim = { path = "../sim", default-features = false, features = ["libm"] }
```

```bash
# Host-side check of the no_std code path:
cargo check --no-default-features --features libm
# Cortex-M4F target check (CI also runs this):
cargo check --no-default-features --features libm --target thumbv7em-none-eabihf
```

`std` uses float methods; `libm` uses `libm::{sinf, cosf, sqrtf, atan2f, ...}`. Enable exactly one (`std` or `libm`) — the crate emits a compile error otherwise. Ported firmware code should validate `is_finite()` inputs and use `f32` on FPU MCUs (fixed-point on FPU-less cores).

## Tests

**86 unit tests** cover every module (PID/integration/anti-windup/derivative, kinematics/arc/Ackermann, filters, quaternions, profiles, pure pursuit, arm FK/IK/Jacobian/DLS, noise models, EKF tracking, particle-filter localization, A*/RRT*, closed-loop robot, path following, invalid-input safety). It runs in CI along with the rest of the repository, including the `thumbv7em-none-eabihf` no_std check.

See the section docs for theory and context: [`README.md`](../README.md), [`04_robotics_foundations.md`](../04_robotics_foundations.md), [`05_robotics_in_rust.md`](../05_robotics_in_rust.md), [`06_projects_and_exercises.md`](../06_projects_and_exercises.md).
