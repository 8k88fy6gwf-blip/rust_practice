//! Project 97: Autonomous Robotics SLAM & Motion Planner
//!
//! Pure-`std` 2D rigid-body SE(2) pose composition, inversion, relative
//! transform, and pose-graph residual computation.

/// A 2D rigid-body pose in SE(2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose2D {
    pub x: f64,
    pub y: f64,
    pub theta: f64,
}

/// Normalizes an angle in radians into `(-pi, pi]`.
pub fn normalize_angle(angle: f64) -> f64 {
    let _ = angle;
    todo!("wrap angle into (-PI, PI]")
}

impl Pose2D {
    /// Identity pose `(0, 0, 0)`.
    pub fn identity() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            theta: 0.0,
        }
    }

    /// Composes `self` followed by local transform `delta` (`self * delta`).
    pub fn compose(self, delta: Self) -> Self {
        let _ = delta;
        todo!("rotate delta translation by self.theta and add")
    }

    /// Inverse rigid transform `self^-1`.
    pub fn inverse(self) -> Self {
        todo!("compute SE(2) inverse")
    }

    /// Relative transform from `self` to `other` (`self^-1 * other`).
    pub fn between(self, other: Self) -> Self {
        let _ = other;
        todo!("return self.inverse().compose(other)")
    }

    /// Transforms a 2D point from this pose's local frame into the world frame.
    pub fn transform_point(self, pt: [f64; 2]) -> [f64; 2] {
        let _ = pt;
        todo!("rotate point by theta and translate by (x, y)")
    }
}

/// Computes the SE(2) pose-graph residual `measured^-1 * (a^-1 * b)`.
pub fn pose_error(a: Pose2D, b: Pose2D, measured: Pose2D) -> Pose2D {
    let _ = (a, b, measured);
    todo!("compute measured.inverse().compose(a.between(b))")
}
