//! Incremental differential-drive odometry from wheel ticks/distances/velocities.

use crate::kinematics::{DifferentialDrive, Pose2D};

/// Maintains a pose estimate integrated from wheel motion.
#[derive(Debug, Clone, Copy)]
pub struct Odometry {
    drive: DifferentialDrive,
    pose: Pose2D,
}

impl Odometry {
    pub fn new(drive: DifferentialDrive) -> Self {
        Self {
            drive,
            pose: Pose2D::default(),
        }
    }

    /// Reset estimated pose (e.g., at startup or relocalization).
    pub fn reset(&mut self, pose: Pose2D) {
        self.pose = pose.wrap_theta();
    }

    pub fn pose(&self) -> Pose2D {
        self.pose
    }

    pub fn drive(&self) -> DifferentialDrive {
        self.drive
    }

    /// Update from *incremental* encoder tick counts since the last call.
    pub fn update_ticks(&mut self, delta_left_ticks: f32, delta_right_ticks: f32) -> Pose2D {
        self.pose = self
            .drive
            .integrate_ticks(self.pose, delta_left_ticks, delta_right_ticks);
        self.pose
    }

    /// Update from incremental wheel travel distances in meters.
    pub fn update_wheel_distances(
        &mut self,
        delta_left_meters: f32,
        delta_right_meters: f32,
    ) -> Pose2D {
        self.pose =
            self.drive
                .integrate_wheel_distances(self.pose, delta_left_meters, delta_right_meters);
        self.pose
    }

    /// Update from wheel linear velocities (m/s) over `dt` seconds.
    pub fn update_velocities(&mut self, v_left: f32, v_right: f32, dt: f32) -> Pose2D {
        self.pose = self
            .drive
            .integrate_velocities(self.pose, v_left, v_right, dt);
        self.pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::PI;

    fn drive() -> DifferentialDrive {
        DifferentialDrive::new(0.30, 0.05, 2048.0)
    }

    #[test]
    fn straight_tick_integration() {
        let d = drive();
        let mut odom = Odometry::new(d);
        let circ = 2.0 * PI * d.wheel_radius;
        for _ in 0..10 {
            odom.update_ticks(d.ticks_per_rev, d.ticks_per_rev);
        }
        let p = odom.pose();
        assert!((p.x - 10.0 * circ).abs() < 1e-3, "x = {}", p.x);
        assert!(p.y.abs() < 1e-4);
        assert!(p.theta.abs() < 1e-4);
    }

    #[test]
    fn forward_turn_forward_makes_rectangle() {
        let d = DifferentialDrive::new(0.5, 0.1, 1000.0);
        let mut odom = Odometry::new(d);
        // Forward 1 m.
        odom.update_wheel_distances(1.0, 1.0);
        // Turn left 90 degrees in place: dtheta = (dr - dl)/L = pi/2 with L=0.5
        // => dr - dl = pi/4 => dr = pi/8, dl = -pi/8.
        odom.update_wheel_distances(-PI / 8.0, PI / 8.0);
        // Forward 1 m.
        odom.update_wheel_distances(1.0, 1.0);
        let p = odom.pose();
        // After forward 1, turn left 90 (facing +y), forward 1 => (1, 1, pi/2).
        assert!((p.x - 1.0).abs() < 1e-3, "x={}", p.x);
        assert!((p.y - 1.0).abs() < 1e-3, "y={}", p.y);
        assert!((p.theta - PI / 2.0).abs() < 1e-3, "theta={}", p.theta);
    }

    #[test]
    fn reset_changes_pose_and_wraps() {
        let mut odom = Odometry::new(drive());
        odom.reset(Pose2D::new(1.5, -2.0, 4.0 * PI));
        let p = odom.pose();
        assert!((p.x - 1.5).abs() < 1e-5);
        assert!((p.y + 2.0).abs() < 1e-5);
        assert!(p.theta.abs() < 1e-4);
    }

    #[test]
    fn velocity_update_matches_distance_update() {
        let d = drive();
        let mut a = Odometry::new(d);
        let mut b = Odometry::new(d);
        a.update_velocities(0.3, 0.5, 0.1);
        b.update_wheel_distances(0.3 * 0.1, 0.5 * 0.1);
        let pa = a.pose();
        let pb = b.pose();
        assert!((pa.x - pb.x).abs() < 1e-5);
        assert!((pa.y - pb.y).abs() < 1e-5);
        assert!((pa.theta - pb.theta).abs() < 1e-5);
    }
}
