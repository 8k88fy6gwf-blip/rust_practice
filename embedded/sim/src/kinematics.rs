//! Planar robot kinematics: differential drive, Ackermann bicycle model,
//! encoder conversion, and pose integration.

use crate::math;
use core::f32::consts::{PI, TAU};

/// 2D pose in a right-handed frame: x forward/right, y left, theta CCW radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose2D {
    pub x: f32,
    pub y: f32,
    pub theta: f32,
}

impl Pose2D {
    pub const fn new(x: f32, y: f32, theta: f32) -> Self {
        Self { x, y, theta }
    }

    /// Wrap heading to `(-pi, pi]` (uses atan2 to stay stable for large angles).
    pub fn wrap_theta(mut self) -> Self {
        self.theta = wrap_to_pi(self.theta);
        self
    }
}

/// Wrap an angle (radians) into `(-pi, pi]`.
pub fn wrap_to_pi(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    let mut a = angle % TAU;
    if a > PI {
        a -= TAU;
    } else if a <= -PI {
        a += TAU;
    }
    a
}

/// Differential-drive geometry.
///
/// Conventions: positive `omega` is CCW; `v_right > v_left` produces positive `omega`.
/// Encoder ticks increase positively when the corresponding wheel moves forward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DifferentialDrive {
    /// Distance between wheel contact centers (m).
    pub wheel_base: f32,
    /// Wheel radius (m).
    pub wheel_radius: f32,
    /// Encoder counts per full wheel revolution (after decoding multiplier).
    pub ticks_per_rev: f32,
}

impl DifferentialDrive {
    pub fn new(wheel_base: f32, wheel_radius: f32, ticks_per_rev: f32) -> Self {
        Self {
            wheel_base,
            wheel_radius,
            ticks_per_rev,
        }
    }

    fn valid(&self) -> bool {
        self.wheel_base > 0.0
            && self.wheel_base.is_finite()
            && self.wheel_radius > 0.0
            && self.wheel_radius.is_finite()
            && self.ticks_per_rev > 0.0
            && self.ticks_per_rev.is_finite()
    }

    /// Forward kinematics: wheel linear speeds (m/s) -> body `(v, omega)`.
    pub fn forward(&self, v_left: f32, v_right: f32) -> (f32, f32) {
        if !self.valid() {
            return (0.0, 0.0);
        }
        (
            (v_left + v_right) * 0.5,
            (v_right - v_left) / self.wheel_base,
        )
    }

    /// Inverse kinematics: body `(v, omega)` -> wheel linear speeds `(v_left, v_right)`.
    pub fn inverse(&self, v: f32, omega: f32) -> (f32, f32) {
        if !self.valid() {
            return (0.0, 0.0);
        }
        let half = omega * self.wheel_base * 0.5;
        (v - half, v + half)
    }

    /// Scale `(v, omega)` down together if either wheel target exceeds `max_wheel_speed`.
    /// Preserves the commanded curvature.
    pub fn clamp_body_command(&self, v: f32, omega: f32, max_wheel_speed: f32) -> (f32, f32) {
        if !max_wheel_speed.is_finite() || max_wheel_speed <= 0.0 {
            return (0.0, 0.0);
        }
        if !v.is_finite() || !omega.is_finite() {
            return (0.0, 0.0);
        }
        let (vl, vr) = self.inverse(v, omega);
        let peak = vl.abs().max(vr.abs());
        if peak <= max_wheel_speed {
            return (v, omega);
        }
        let scale = max_wheel_speed / peak;
        (v * scale, omega * scale)
    }

    /// Convert wheel encoder ticks into wheel travel distance (m).
    pub fn wheel_distance_from_ticks(&self, ticks: f32) -> f32 {
        if !self.valid() {
            return 0.0;
        }
        ticks / self.ticks_per_rev * TAU * self.wheel_radius
    }

    /// Convert wheel travel distance (m) into encoder ticks.
    pub fn ticks_from_wheel_distance(&self, distance: f32) -> f32 {
        if !self.valid() {
            return 0.0;
        }
        distance / (TAU * self.wheel_radius) * self.ticks_per_rev
    }

    /// Integrate a pose from wheel travel increments `(delta_left, delta_right)` in meters.
    /// Uses the exact arc formula (falls back to midpoint for near-zero rotation).
    pub fn integrate_wheel_distances(
        &self,
        pose: Pose2D,
        delta_left: f32,
        delta_right: f32,
    ) -> Pose2D {
        if !self.valid() || !delta_left.is_finite() || !delta_right.is_finite() {
            return pose;
        }
        let ds = 0.5 * (delta_left + delta_right);
        let dtheta = (delta_right - delta_left) / self.wheel_base;
        let theta = pose.theta;
        let (x, y) = if dtheta.abs() < 1e-5 {
            let mid = theta + 0.5 * dtheta;
            (pose.x + ds * math::cos(mid), pose.y + ds * math::sin(mid))
        } else {
            let radius = ds / dtheta;
            (
                pose.x + radius * (math::sin(theta + dtheta) - math::sin(theta)),
                pose.y + radius * (math::cos(theta) - math::cos(theta + dtheta)),
            )
        };
        Pose2D {
            x,
            y,
            theta: wrap_to_pi(theta + dtheta),
        }
    }

    /// Integrate a pose from wheel linear speeds (m/s) over `dt` seconds.
    pub fn integrate_velocities(&self, pose: Pose2D, v_left: f32, v_right: f32, dt: f32) -> Pose2D {
        if !dt.is_finite() || dt <= 0.0 {
            return pose;
        }
        self.integrate_wheel_distances(pose, v_left * dt, v_right * dt)
    }

    /// Integrate a pose from encoder tick deltas using `dt` (currently unused except
    /// for API symmetry with velocity integration; distance comes from ticks).
    pub fn integrate_ticks(
        &self,
        pose: Pose2D,
        delta_left_ticks: f32,
        delta_right_ticks: f32,
    ) -> Pose2D {
        let dl = self.wheel_distance_from_ticks(delta_left_ticks);
        let dr = self.wheel_distance_from_ticks(delta_right_ticks);
        self.integrate_wheel_distances(pose, dl, dr)
    }
}

/// Kinematic bicycle model for a car-like (Ackermann) robot, rear-axle reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ackermann {
    /// Distance between front and rear axles (m).
    pub wheel_base: f32,
    /// Maximum steering angle magnitude (radians).
    pub max_steer: f32,
}

impl Ackermann {
    pub fn new(wheel_base: f32, max_steer: f32) -> Self {
        Self {
            wheel_base,
            max_steer: max_steer.abs(),
        }
    }

    /// Clamp steering angle to [-max_steer, max_steer].
    pub fn clamp_steer(&self, steer: f32) -> f32 {
        steer.clamp(-self.max_steer, self.max_steer)
    }

    /// Path curvature `kappa = tan(delta) / L` for a steering angle.
    pub fn curvature(&self, steer: f32) -> f32 {
        if self.wheel_base <= 0.0 {
            return 0.0;
        }
        math::tan(self.clamp_steer(steer)) / self.wheel_base
    }

    /// Steering angle for a desired curvature (clamped to steering limits).
    pub fn steer_from_curvature(&self, curvature: f32) -> f32 {
        if self.wheel_base <= 0.0 || !curvature.is_finite() {
            return 0.0;
        }
        self.clamp_steer(math::atan(curvature * self.wheel_base))
    }

    /// Advance the rear-axle pose by `(speed, steer)` for `dt` seconds.
    pub fn step(&self, pose: Pose2D, speed: f32, steer: f32, dt: f32) -> Pose2D {
        if !dt.is_finite() || dt <= 0.0 || !speed.is_finite() || self.wheel_base <= 0.0 {
            return pose;
        }
        let steer = self.clamp_steer(steer);
        let dtheta = speed * math::tan(steer) / self.wheel_base * dt;
        let ds = speed * dt;
        let (x, y) = if dtheta.abs() < 1e-5 {
            let mid = pose.theta + 0.5 * dtheta;
            (pose.x + ds * math::cos(mid), pose.y + ds * math::sin(mid))
        } else {
            let radius = ds / dtheta;
            (
                pose.x + radius * (math::sin(pose.theta + dtheta) - math::sin(pose.theta)),
                pose.y + radius * (math::cos(pose.theta) - math::cos(pose.theta + dtheta)),
            )
        };
        Pose2D {
            x,
            y,
            theta: wrap_to_pi(pose.theta + dtheta),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive() -> DifferentialDrive {
        DifferentialDrive::new(0.30, 0.05, 2048.0)
    }

    #[test]
    fn forward_inverse_roundtrip() {
        let d = drive();
        for &(v, w) in &[(1.0, 0.0), (0.0, 1.5), (0.7, -0.8), (-0.5, 0.2)] {
            let (vl, vr) = d.inverse(v, w);
            let (v2, w2) = d.forward(vl, vr);
            assert!((v - v2).abs() < 1e-5);
            assert!((w - w2).abs() < 1e-5);
        }
    }

    #[test]
    fn pure_translation_straight_line() {
        let d = drive();
        let p = d.integrate_velocities(Pose2D::default(), 1.0, 1.0, 2.0);
        assert!((p.x - 2.0).abs() < 1e-5);
        assert!(p.y.abs() < 1e-5);
        assert!(p.theta.abs() < 1e-5);
    }

    #[test]
    fn spin_in_place() {
        let d = drive();
        // v_left = -0.5, v_right = 0.5, L=0.3 => omega = 1/0.3 rad/s.
        let omega = 1.0 / d.wheel_base * 1.0;
        let (vl, vr) = d.inverse(0.0, omega);
        assert!((vl + 0.5).abs() < 1e-5 && (vr - 0.5).abs() < 1e-5);
        let t = 0.3;
        let p = d.integrate_velocities(Pose2D::default(), vl, vr, t);
        assert!(p.x.abs() < 1e-5);
        assert!(p.y.abs() < 1e-5);
        assert!((p.theta - 1.0).abs() < 1e-4);
    }

    #[test]
    fn exact_arc_quarter_circle() {
        // Arc of radius R=1m, 90 degrees: ds = R*theta = pi/2.
        let d = DifferentialDrive::new(1.0, 0.1, 100.0);
        // Choose virtual wheel increments for theta=pi/2, center at (0, 1):
        // turning left => right wheel travels more. ds = pi/2, dtheta = pi/2,
        // dr - dl = L*dtheta = pi/2, dr + dl = 2*ds = pi => dr = 3pi/4, dl = pi/4.
        let dl = PI / 4.0;
        let dr = 3.0 * PI / 4.0;
        let p = d.integrate_wheel_distances(Pose2D::default(), dl, dr);
        // Expected end pose: (1, 1, pi/2).
        assert!((p.x - 1.0).abs() < 1e-4, "x={}", p.x);
        assert!((p.y - 1.0).abs() < 1e-4, "y={}", p.y);
        assert!((p.theta - PI / 2.0).abs() < 1e-4);
    }

    #[test]
    fn encoder_ticks_roundtrip() {
        let d = drive();
        let ticks = 1024.0;
        let dist = d.wheel_distance_from_ticks(ticks);
        let back = d.ticks_from_wheel_distance(dist);
        assert!((ticks - back).abs() < 1e-3);
        let expected = PI * d.wheel_radius; // half revolution
        assert!((dist - expected).abs() < 1e-5);
    }

    #[test]
    fn clamp_body_command_preserves_curvature() {
        let d = drive();
        let (v, w) = d.clamp_body_command(5.0, 2.0, 1.0);
        let (vl, vr) = d.inverse(v, w);
        assert!(vl.abs() <= 1.0 + 1e-5 && vr.abs() <= 1.0 + 1e-5);
        assert!((vr.abs() - 1.0).abs() < 1e-5);
        // Ratio v/w (curvature radius) preserved.
        assert!(((v / w) - (5.0 / 2.0)).abs() < 1e-4);
    }

    #[test]
    fn wrap_to_pi_behaviour() {
        assert!((wrap_to_pi(0.0)).abs() < 1e-6);
        assert!((wrap_to_pi(PI + 0.1) - (-PI + 0.1)).abs() < 1e-5);
        assert!((wrap_to_pi(-PI - 0.1) - (PI - 0.1)).abs() < 1e-5);
        assert!((wrap_to_pi(5.0 * TAU + 0.5) - 0.5).abs() < 1e-4);
        assert_eq!(wrap_to_pi(f32::NAN), 0.0);
    }

    #[test]
    fn invalid_inputs_are_safe() {
        let d = drive();
        let p = d.integrate_wheel_distances(Pose2D::default(), f32::NAN, 1.0);
        assert_eq!(p, Pose2D::default());
        let p = d.integrate_velocities(Pose2D::default(), 1.0, 1.0, -1.0);
        assert_eq!(p, Pose2D::default());
        let bad = DifferentialDrive::new(0.0, 0.05, 100.0);
        assert_eq!(bad.forward(1.0, 2.0), (0.0, 0.0));
    }

    #[test]
    fn ackermann_straight_and_turning_radius() {
        let car = Ackermann::new(2.5, 0.6);
        let p = car.step(Pose2D::default(), 1.0, 0.0, 2.0);
        assert!((p.x - 2.0).abs() < 1e-4 && p.y.abs() < 1e-5);

        // Constant steering => circle of radius R = L / tan(delta).
        let steer = 0.3f32;
        let radius = 2.5 / steer.tan();
        let mut pose = Pose2D::default();
        let dt = 0.001;
        let steps = 10_000;
        let speed = 1.0;
        for _ in 0..steps {
            pose = car.step(pose, speed, steer, dt);
        }
        // Traveled 10 m along arc => distance from origin = 2 R sin(arc/2R).
        let arc = speed * dt * steps as f32;
        let expected = 2.0 * radius * (arc / (2.0 * radius)).sin();
        let actual = (pose.x * pose.x + pose.y * pose.y).sqrt();
        assert!(
            (actual - expected).abs() < 0.02,
            "actual={actual} expected={expected}"
        );
    }

    #[test]
    fn ackermann_steer_clamped_and_invertible() {
        let car = Ackermann::new(2.0, 0.5);
        assert_eq!(car.clamp_steer(10.0), 0.5);
        let k = car.curvature(0.25);
        let steer = car.steer_from_curvature(k);
        assert!((steer - 0.25).abs() < 1e-5);
        let k_clamped = car.curvature(10.0);
        assert!((k_clamped - 0.5f32.tan() / 2.0).abs() < 1e-5);
    }
}
