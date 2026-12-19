//! Closed-loop differential-drive rover simulation.
//!
//! Combines two first-order motor plants, two velocity PIDs, differential-drive
//! kinematics/odometry, and a pure-pursuit path follower. This is the host model
//! to validate control/kinematics/filter code before porting it to firmware.

use crate::kinematics::{wrap_to_pi, DifferentialDrive, Pose2D};
use crate::odometry::Odometry;
use crate::pid::{Pid, PidConfig};
use crate::pure_pursuit::{select_lookahead, PurePursuit};

/// Rover + controller configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RobotConfig {
    pub wheel_base: f32,
    pub wheel_radius: f32,
    pub ticks_per_rev: f32,
    /// Maximum wheel linear speed (m/s); also the motor plant's speed at duty ±1.
    pub max_wheel_speed: f32,
    /// First-order motor time constant (seconds).
    pub motor_time_constant: f32,
    /// Control/simulation timestep (seconds).
    pub dt: f32,
    /// Pure-pursuit lookahead distance (m).
    pub lookahead: f32,
    /// Wheel velocity-loop PID configuration (output is motor duty in [-1, 1]).
    pub pid: PidConfig,
}

impl Default for RobotConfig {
    fn default() -> Self {
        Self {
            wheel_base: 0.30,
            wheel_radius: 0.05,
            ticks_per_rev: 2048.0,
            max_wheel_speed: 1.0,
            motor_time_constant: 0.08,
            dt: 0.005,
            lookahead: 0.6,
            pid: PidConfig {
                kp: 4.0,
                ki: 25.0,
                kd: 0.05,
                output_min: -1.0,
                output_max: 1.0,
                integral_min: -1.0,
                integral_max: 1.0,
                derivative_filter_tau: 0.02,
            },
        }
    }
}

/// First-order DC motor + wheel plant: `dv/dt = (duty * max_speed - v) / tau`.
#[derive(Debug, Clone, Copy)]
pub struct MotorPlant {
    velocity: f32,
    time_constant: f32,
    max_speed: f32,
}

impl MotorPlant {
    pub fn new(time_constant: f32, max_speed: f32) -> Self {
        Self {
            velocity: 0.0,
            time_constant: if time_constant.is_finite() && time_constant > 0.0 {
                time_constant
            } else {
                0.0
            },
            max_speed: if max_speed.is_finite() && max_speed > 0.0 {
                max_speed
            } else {
                0.0
            },
        }
    }

    /// Advance with motor duty in `[-1, 1]` for `dt` seconds; returns new velocity.
    pub fn step(&mut self, duty: f32, dt: f32) -> f32 {
        if !duty.is_finite() || !dt.is_finite() || dt <= 0.0 {
            return self.velocity;
        }
        let duty = duty.clamp(-1.0, 1.0);
        let target = duty * self.max_speed;
        let alpha = if self.time_constant > 0.0 {
            dt / (self.time_constant + dt)
        } else {
            1.0
        };
        self.velocity += alpha * (target - self.velocity);
        self.velocity = self.velocity.clamp(-self.max_speed, self.max_speed);
        self.velocity
    }

    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    pub fn reset(&mut self) {
        self.velocity = 0.0;
    }
}

/// Closed-loop differential-drive robot with wheel velocity PIDs and odometry.
#[derive(Debug, Clone)]
pub struct DiffDriveRobot {
    config: RobotConfig,
    drive: DifferentialDrive,
    odometry: Odometry,
    left_motor: MotorPlant,
    right_motor: MotorPlant,
    left_pid: Pid,
    right_pid: Pid,
}

impl DiffDriveRobot {
    pub fn new(config: RobotConfig) -> Self {
        let drive =
            DifferentialDrive::new(config.wheel_base, config.wheel_radius, config.ticks_per_rev);
        Self {
            config,
            drive,
            odometry: Odometry::new(drive),
            left_motor: MotorPlant::new(config.motor_time_constant, config.max_wheel_speed),
            right_motor: MotorPlant::new(config.motor_time_constant, config.max_wheel_speed),
            left_pid: Pid::new(config.pid),
            right_pid: Pid::new(config.pid),
        }
    }

    pub fn config(&self) -> &RobotConfig {
        &self.config
    }

    pub fn pose(&self) -> Pose2D {
        self.odometry.pose()
    }

    pub fn left_velocity(&self) -> f32 {
        self.left_motor.velocity()
    }

    pub fn right_velocity(&self) -> f32 {
        self.right_motor.velocity()
    }

    /// Measured body twist `(v, omega)` from wheel velocities.
    pub fn body_twist(&self) -> (f32, f32) {
        self.drive
            .forward(self.left_motor.velocity(), self.right_motor.velocity())
    }

    pub fn reset(&mut self, pose: Pose2D) {
        self.odometry.reset(pose);
        self.left_motor.reset();
        self.right_motor.reset();
        self.left_pid.reset();
        self.right_pid.reset();
    }

    /// Advance one timestep with body velocity command `(v_mps, omega_radps)`.
    /// Command is clamped/curvature-preserving and wheel targets are tracked by PIDs.
    pub fn step(&mut self, command_v: f32, command_omega: f32) -> Pose2D {
        let dt = self.config.dt;
        let (v, omega) =
            self.drive
                .clamp_body_command(command_v, command_omega, self.config.max_wheel_speed);
        let (left_setpoint, right_setpoint) = self.drive.inverse(v, omega);
        let left_meas = self.left_motor.velocity();
        let right_meas = self.right_motor.velocity();
        let left_duty = self.left_pid.update(left_setpoint, left_meas, dt);
        let right_duty = self.right_pid.update(right_setpoint, right_meas, dt);
        let left_new = self.left_motor.step(left_duty, dt);
        let right_new = self.right_motor.step(right_duty, dt);
        self.odometry.update_velocities(left_new, right_new, dt)
    }
}

/// Result of a closed-loop path-following simulation.
#[derive(Debug, Clone)]
pub struct PathFollowReport {
    pub trajectory: Vec<Pose2D>,
    pub steps: usize,
    pub elapsed_s: f32,
    pub final_distance_to_goal: f32,
    pub max_abs_wheel_velocity: f32,
    pub completed: bool,
}

/// Simulate a differential-drive robot following a polyline with pure pursuit.
/// Slows down near the final goal and stops when within `arrival_tolerance`.
pub fn simulate_path_follow(
    start: Pose2D,
    path: &[(f32, f32)],
    config: RobotConfig,
    cruise_speed: f32,
    arrival_tolerance: f32,
    max_steps: usize,
) -> PathFollowReport {
    let goal = match path.last().copied() {
        Some(g) => g,
        None => {
            return PathFollowReport {
                trajectory: Vec::new(),
                steps: 0,
                elapsed_s: 0.0,
                final_distance_to_goal: 0.0,
                max_abs_wheel_velocity: 0.0,
                completed: false,
            };
        }
    };
    let cruise = if cruise_speed.is_finite() {
        cruise_speed.abs().min(config.max_wheel_speed)
    } else {
        0.0
    };
    let tol = if arrival_tolerance.is_finite() && arrival_tolerance > 0.0 {
        arrival_tolerance
    } else {
        0.1
    };
    let pursuit = PurePursuit::new(config.lookahead);
    let mut robot = DiffDriveRobot::new(config);
    robot.reset(start);
    let mut trajectory = Vec::with_capacity(max_steps.min(4096) + 1);
    trajectory.push(robot.pose());
    let mut max_abs_wheel_velocity = 0.0f32;
    let mut completed = false;
    let mut steps = 0usize;

    for _ in 0..max_steps {
        let pose = robot.pose();
        let dist_goal = ((goal.0 - pose.x).powi(2) + (goal.1 - pose.y).powi(2)).sqrt();
        if dist_goal <= tol {
            completed = true;
            break;
        }
        let target = select_lookahead(pose, path, pursuit.lookahead).unwrap_or(goal);
        let curvature = pursuit.curvature(pose, target);
        // Slow down close to the goal for a clean stop.
        let slowdown = if dist_goal < 0.6 {
            (dist_goal / 0.6).clamp(0.15, 1.0)
        } else {
            1.0
        };
        let linear = cruise * slowdown;
        let omega = linear * curvature;
        let new_pose = robot.step(linear, omega);
        steps += 1;
        max_abs_wheel_velocity = max_abs_wheel_velocity
            .max(robot.left_velocity().abs())
            .max(robot.right_velocity().abs());
        // Keep theta wrapped for report readability.
        trajectory.push(Pose2D {
            x: new_pose.x,
            y: new_pose.y,
            theta: wrap_to_pi(new_pose.theta),
        });
    }

    let final_pose = robot.pose();
    let final_distance_to_goal =
        ((goal.0 - final_pose.x).powi(2) + (goal.1 - final_pose.y).powi(2)).sqrt();
    if final_distance_to_goal <= tol {
        completed = true;
    }
    PathFollowReport {
        trajectory,
        steps,
        elapsed_s: steps as f32 * config.dt,
        final_distance_to_goal,
        max_abs_wheel_velocity,
        completed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motor_plant_first_order_response_and_clamp() {
        let mut m = MotorPlant::new(0.1, 2.0);
        // Duty 0.5 * max_speed 2.0 = target 1.0 m/s; after one time constant
        // the velocity reaches ~63.2% of target.
        for _ in 0..100 {
            m.step(0.5, 0.001);
        }
        let expected = 1.0 * (1.0 - (-1.0f32).exp());
        assert!((m.velocity() - expected).abs() < 0.02, "v={}", m.velocity());
        // Duty beyond ±1 is clamped to max speed.
        let mut m2 = MotorPlant::new(0.01, 1.0);
        for _ in 0..1000 {
            m2.step(100.0, 0.001);
        }
        assert!(m2.velocity() <= 1.0 + 1e-5);
        m2.reset();
        assert_eq!(m2.velocity(), 0.0);
        assert_eq!(m.step(f32::NAN, 0.01), m.velocity());
        assert_eq!(m.step(1.0, -1.0), m.velocity());
    }

    #[test]
    fn straight_command_reaches_target_velocity() {
        let mut robot = DiffDriveRobot::new(RobotConfig::default());
        for _ in 0..1200 {
            // 6 seconds
            robot.step(0.6, 0.0);
        }
        let (vl, vr) = (robot.left_velocity(), robot.right_velocity());
        assert!((vl - 0.6).abs() < 0.03, "vl={vl}");
        assert!((vr - 0.6).abs() < 0.03, "vr={vr}");
        let p = robot.pose();
        assert!(p.x > 2.5, "x={}", p.x);
        assert!(p.y.abs() < 0.05, "y={}", p.y);
        assert!(p.theta.abs() < 0.05, "theta={}", p.theta);
    }

    #[test]
    fn turn_in_place_command() {
        let mut robot = DiffDriveRobot::new(RobotConfig::default());
        // Pure rotation: v=0, omega=1.5 rad/s => wheels ±0.5*1.5*0.3 = ±0.225.
        for _ in 0..2000 {
            robot.step(0.0, 1.5);
        }
        let (v, omega) = robot.body_twist();
        assert!(v.abs() < 0.02, "v={v}");
        assert!((omega - 1.5).abs() < 0.08, "omega={omega}");
        let p = robot.pose();
        assert!(p.x.abs() < 0.05 && p.y.abs() < 0.05, "p={p:?}");
        assert!(p.theta > 1.5, "theta={}", p.theta);
    }

    #[test]
    fn extreme_and_invalid_commands_stay_bounded() {
        let mut robot = DiffDriveRobot::new(RobotConfig::default());
        for _ in 0..100 {
            robot.step(100.0, 100.0);
            assert!(robot.left_velocity().abs() <= 1.0 + 1e-4);
            assert!(robot.right_velocity().abs() <= 1.0 + 1e-4);
        }
        let p = robot.pose();
        assert!(p.x.is_finite() && p.y.is_finite() && p.theta.is_finite());
        for _ in 0..10 {
            robot.step(f32::NAN, 0.0);
        }
        let p2 = robot.pose();
        assert!(p2.x.is_finite() && p2.y.is_finite());
    }

    #[test]
    fn reset_restores_start_state() {
        let mut robot = DiffDriveRobot::new(RobotConfig::default());
        for _ in 0..200 {
            robot.step(0.5, 0.2);
        }
        robot.reset(Pose2D::new(1.0, 2.0, 0.3));
        assert_eq!(robot.left_velocity(), 0.0);
        assert_eq!(robot.right_velocity(), 0.0);
        let p = robot.pose();
        assert!((p.x - 1.0).abs() < 1e-5 && (p.y - 2.0).abs() < 1e-5);
        assert!((p.theta - 0.3).abs() < 1e-5);
    }

    #[test]
    fn pure_pursuit_follows_straight_path() {
        let path = [(0.0, 0.0), (4.0, 0.0)];
        let report = simulate_path_follow(
            Pose2D::default(),
            &path,
            RobotConfig::default(),
            0.5,
            0.1,
            4000,
        );
        assert!(report.completed, "report={report:?}");
        assert!(report.final_distance_to_goal <= 0.1 + 1e-3);
        assert!(report.trajectory.len() > 100);
        assert!(report.max_abs_wheel_velocity <= 1.0 + 1e-3);
        let last = *report.trajectory.last().unwrap();
        assert!(last.x > 3.8, "last={last:?}");
        assert!(last.y.abs() < 0.15, "last={last:?}");
    }

    #[test]
    fn pure_pursuit_follows_curved_path() {
        let path = [(0.0, 0.0), (1.5, 0.0), (3.0, 1.0), (4.5, 1.0)];
        let report = simulate_path_follow(
            Pose2D::default(),
            &path,
            RobotConfig::default(),
            0.45,
            0.12,
            6000,
        );
        assert!(report.completed, "report={report:?}");
        assert!(report.final_distance_to_goal <= 0.12 + 1e-3);
        let last = *report.trajectory.last().unwrap();
        assert!(last.x > 4.2, "last={last:?}");
        assert!((last.y - 1.0).abs() < 0.2, "last={last:?}");
        assert!(report.max_abs_wheel_velocity <= 1.0 + 1e-3);
    }

    #[test]
    fn path_follow_empty_path_is_not_completed() {
        let report = simulate_path_follow(
            Pose2D::default(),
            &[],
            RobotConfig::default(),
            0.5,
            0.1,
            100,
        );
        assert!(!report.completed);
        assert_eq!(report.steps, 0);
    }

    #[test]
    fn path_follow_already_at_goal_completes_immediately() {
        let path = [(1.0, 1.0), (2.0, 2.0)];
        let report = simulate_path_follow(
            Pose2D::new(2.0, 2.0, 0.0),
            &path,
            RobotConfig::default(),
            0.5,
            0.1,
            100,
        );
        assert!(report.completed);
        assert_eq!(report.steps, 0);
    }
}
