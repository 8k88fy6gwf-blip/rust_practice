//! `no_std` wheel controller tying `embedded_sim` core math (differential-drive
//! kinematics + PID) to the firmware template. No allocation; fixed-size state.

use embedded_sim::kinematics::{DifferentialDrive, Pose2D};
use embedded_sim::pid::{Pid, PidConfig};

/// Wheel controller configuration (all SI units, duty output in `[-1, 1]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelControlConfig {
    pub wheel_base: f32,
    pub wheel_radius: f32,
    pub ticks_per_rev: f32,
    pub max_wheel_speed_m_s: f32,
    pub pid: PidConfig,
}

impl Default for WheelControlConfig {
    fn default() -> Self {
        Self {
            wheel_base: 0.30,
            wheel_radius: 0.05,
            ticks_per_rev: 2048.0,
            max_wheel_speed_m_s: 1.0,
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

/// Differential-drive wheel velocity controller + pose integrator.
#[derive(Debug, Clone, Copy)]
pub struct WheelController {
    drive: DifferentialDrive,
    left_pid: Pid,
    right_pid: Pid,
    max_wheel_speed: f32,
    left_target: f32,
    right_target: f32,
}

impl WheelController {
    pub fn new(config: WheelControlConfig) -> Self {
        let drive =
            DifferentialDrive::new(config.wheel_base, config.wheel_radius, config.ticks_per_rev);
        let max_wheel_speed =
            if config.max_wheel_speed_m_s.is_finite() && config.max_wheel_speed_m_s > 0.0 {
                config.max_wheel_speed_m_s
            } else {
                0.0
            };
        Self {
            drive,
            left_pid: Pid::new(config.pid),
            right_pid: Pid::new(config.pid),
            max_wheel_speed,
            left_target: 0.0,
            right_target: 0.0,
        }
    }

    pub fn drive(&self) -> DifferentialDrive {
        self.drive
    }

    pub fn wheel_targets(&self) -> (f32, f32) {
        (self.left_target, self.right_target)
    }

    /// Convert a body twist command `(linear_m_s, angular_rad_s)` into clamped wheel
    /// speed targets. Curvature is preserved when saturation requires scaling down.
    pub fn set_body_command(&mut self, linear_m_s: f32, angular_rad_s: f32) -> (f32, f32) {
        let (v, omega) =
            self.drive
                .clamp_body_command(linear_m_s, angular_rad_s, self.max_wheel_speed);
        let (left, right) = self.drive.inverse(v, omega);
        self.left_target = left;
        self.right_target = right;
        (left, right)
    }

    /// Update both wheel velocity PIDs from measured wheel speeds (m/s); returns
    /// normalized motor duties `(left, right)` in `[-1, 1]`.
    pub fn update_duties(
        &mut self,
        measured_left_m_s: f32,
        measured_right_m_s: f32,
        dt_s: f32,
    ) -> (f32, f32) {
        let left = self
            .left_pid
            .update(self.left_target, measured_left_m_s, dt_s);
        let right = self
            .right_pid
            .update(self.right_target, measured_right_m_s, dt_s);
        (left, right)
    }

    /// Integrate a pose from incremental wheel encoder ticks (using `no_std` sim math).
    pub fn integrate_ticks(
        &self,
        pose: Pose2D,
        delta_left_ticks: f32,
        delta_right_ticks: f32,
    ) -> Pose2D {
        self.drive
            .integrate_ticks(pose, delta_left_ticks, delta_right_ticks)
    }

    /// Integrate a pose from measured wheel velocities and `dt`.
    pub fn integrate_velocities(
        &self,
        pose: Pose2D,
        left_m_s: f32,
        right_m_s: f32,
        dt_s: f32,
    ) -> Pose2D {
        self.drive
            .integrate_velocities(pose, left_m_s, right_m_s, dt_s)
    }

    pub fn reset(&mut self) {
        self.left_pid.reset();
        self.right_pid.reset();
        self.left_target = 0.0;
        self.right_target = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_command_maps_and_clamps_wheel_targets() {
        let mut c = WheelController::new(WheelControlConfig::default());
        let (l, r) = c.set_body_command(0.5, 0.0);
        assert!((l - 0.5).abs() < 1e-5 && (r - 0.5).abs() < 1e-5);
        assert_eq!(c.wheel_targets(), (l, r));

        // Turn in place: v=0, omega=2 => wheels ± omega*L/2 = ±0.3.
        let (l, r) = c.set_body_command(0.0, 2.0);
        assert!((l + 0.3).abs() < 1e-5 && (r - 0.3).abs() < 1e-5);

        // Extreme command clamps max wheel speed while preserving curvature ratio.
        let (l, r) = c.set_body_command(10.0, 5.0);
        assert!(l.abs() <= 1.0 + 1e-5 && r.abs() <= 1.0 + 1e-5);
        assert!((r.abs() - 1.0).abs() < 1e-5);
        let v = (l + r) * 0.5;
        let omega = (r - l) / c.drive().wheel_base;
        assert!(((v / omega) - 2.0).abs() < 1e-4);
        // NaN command -> safe zeros.
        let (l, r) = c.set_body_command(f32::NAN, 1.0);
        assert_eq!((l, r), (0.0, 0.0));
    }

    #[test]
    fn pid_duties_have_sign_and_clamp_to_duty_range() {
        let mut c = WheelController::new(WheelControlConfig::default());
        c.set_body_command(0.5, 0.0);
        let (dl, dr) = c.update_duties(0.0, 0.0, 0.01);
        assert!(dl > 0.0 && dl <= 1.0);
        assert!(dr > 0.0 && dr <= 1.0);
        // Huge positive measurement -> negative duty (braking), clamped.
        let (dl, dr) = c.update_duties(100.0, 100.0, 0.01);
        assert!((-1.0..0.0).contains(&dl));
        assert!((-1.0..0.0).contains(&dr));
        // Invalid dt returns 0 and leaves state safe.
        assert_eq!(c.update_duties(0.5, 0.5, 0.0), (0.0, 0.0));
        c.reset();
        assert_eq!(c.wheel_targets(), (0.0, 0.0));
    }

    #[test]
    fn pose_integration_uses_encoder_ticks_and_velocities() {
        let c = WheelController::new(WheelControlConfig::default());
        let d = c.drive();
        let circ = core::f32::consts::TAU * d.wheel_radius;
        let ticks = d.ticks_from_wheel_distance(circ);
        let pose = Pose2D::default();
        let p = c.integrate_ticks(pose, ticks, ticks);
        assert!((p.x - circ).abs() < 1e-3, "x={}", p.x);
        assert!(p.y.abs() < 1e-4 && p.theta.abs() < 1e-4);

        let p = c.integrate_velocities(Pose2D::default(), 0.5, 0.5, 2.0);
        assert!((p.x - 1.0).abs() < 1e-4);
    }
}
