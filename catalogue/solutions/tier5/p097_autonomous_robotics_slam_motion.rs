//! Project 97: Autonomous Robotics SLAM & Motion Planner
//!
//! Pure-`std` 2D rigid-body SE(2) pose composition, inversion, relative
//! transform, and pose-graph residual computation.

use std::f64::consts::PI;

/// A 2D rigid-body pose in SE(2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose2D {
    pub x: f64,
    pub y: f64,
    pub theta: f64,
}

/// Normalizes an angle in radians into `(-pi, pi]`.
pub fn normalize_angle(mut angle: f64) -> f64 {
    let two_pi = 2.0 * PI;
    angle = (angle + PI).rem_euclid(two_pi) - PI;
    if angle <= -PI {
        PI
    } else {
        angle
    }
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
        let (s, c) = self.theta.sin_cos();
        Self {
            x: self.x + c * delta.x - s * delta.y,
            y: self.y + s * delta.x + c * delta.y,
            theta: normalize_angle(self.theta + delta.theta),
        }
    }

    /// Inverse rigid transform `self^-1`.
    pub fn inverse(self) -> Self {
        let (s, c) = self.theta.sin_cos();
        Self {
            x: -(c * self.x + s * self.y),
            y: s * self.x - c * self.y,
            theta: normalize_angle(-self.theta),
        }
    }

    /// Relative transform from `self` to `other` (`self^-1 * other`).
    pub fn between(self, other: Self) -> Self {
        self.inverse().compose(other)
    }

    /// Transforms a 2D point from this pose's local frame into the world frame.
    pub fn transform_point(self, pt: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.theta.sin_cos();
        [
            self.x + c * pt[0] - s * pt[1],
            self.y + s * pt[0] + c * pt[1],
        ]
    }
}

/// Computes the SE(2) pose-graph residual `measured^-1 * (a^-1 * b)`.
pub fn pose_error(a: Pose2D, b: Pose2D, measured: Pose2D) -> Pose2D {
    measured.inverse().compose(a.between(b))
}
