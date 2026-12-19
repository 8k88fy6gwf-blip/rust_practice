# `embedded_sim` — Host Simulation & Algorithm Lab

A std-only Rust library that models the control, kinematics, filtering, transforms, and closed-loop simulation used in the embedded Rust & robotics section. Use it on your laptop before flashing hardware; the pure math ports directly to `#![no_std]` firmware.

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
| [`filters`](src/filters.rs) | `LowPass`, `MovingAverage<N>` (no alloc), `ComplementaryFilter` (gyro+accel), `KalmanFilter1D` | IMU attitude, battery/current smoothing, sensor noise |
| [`transform`](src/transform.rs) | `Vec3`, `Quat` (axis-angle, ZYX Euler, Hamilton multiply, rotate, inverse, slerp), conventions documented | IMU orientation, arm/robot frames, TF-like transforms |
| [`profile`](src/profile.rs) | `TrapezoidalProfile`: signed point-to-point motion with max velocity/acceleration, position/velocity/acceleration samples | Stepper/servo/arm trajectories, smooth velocity setpoints |
| [`pure_pursuit`](src/pure_pursuit.rs) | `PurePursuit`, `select_lookahead`: robot-frame target, curvature `2y/d²`, angular velocity, polyline lookahead | Local path follower |
| [`robot`](src/robot.rs) | `MotorPlant`, `RobotConfig`, `DiffDriveRobot`, `simulate_path_follow`: two motor plants + wheel velocity PIDs + odometry + pure pursuit | End-to-end firmware control loop model |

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

## Tests

The crate has unit tests for every module (PID/integration/anti-windup/derivative, kinematics/arc/Ackermann, filters, quaternions, profiles, pure pursuit, closed-loop robot, path following, invalid-input safety). It runs in CI along with the rest of the repository.

See the section docs for theory and context: [`README.md`](../README.md), [`04_robotics_foundations.md`](../04_robotics_foundations.md), [`05_robotics_in_rust.md`](../05_robotics_in_rust.md), [`06_projects_and_exercises.md`](../06_projects_and_exercises.md).
