//! Geometric pure-pursuit path following for planar robots.

use crate::kinematics::Pose2D;
use crate::math;

/// Pure-pursuit controller parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PurePursuit {
    /// Lookahead distance along the path (m). Must be > 0 for useful behavior.
    pub lookahead: f32,
}

impl PurePursuit {
    pub fn new(lookahead: f32) -> Self {
        Self {
            lookahead: if lookahead.is_finite() && lookahead > 0.0 {
                lookahead
            } else {
                0.1
            },
        }
    }

    /// Transform a world point into the robot body frame (`x` forward, `y` left).
    pub fn to_robot_frame(pose: Pose2D, point: (f32, f32)) -> (f32, f32) {
        let dx = point.0 - pose.x;
        let dy = point.1 - pose.y;
        let (s, c) = math::sin_cos(pose.theta);
        (c * dx + s * dy, -s * dx + c * dy)
    }

    /// Curvature `kappa = 2 * y_robot / (x_robot^2 + y_robot^2)` toward a target point.
    /// Returns 0 if the target is too close or non-finite.
    pub fn curvature_to_point(pose: Pose2D, point: (f32, f32)) -> f32 {
        if !point.0.is_finite() || !point.1.is_finite() {
            return 0.0;
        }
        let (x, y) = Self::to_robot_frame(pose, point);
        let d2 = x * x + y * y;
        if d2 < 1e-8 || !d2.is_finite() {
            0.0
        } else {
            2.0 * y / d2
        }
    }

    /// Curvature toward the chosen target point.
    pub fn curvature(&self, pose: Pose2D, target: (f32, f32)) -> f32 {
        Self::curvature_to_point(pose, target)
    }

    /// Angular velocity command (`omega = v * kappa`).
    pub fn angular_velocity(&self, pose: Pose2D, target: (f32, f32), linear_speed: f32) -> f32 {
        if !linear_speed.is_finite() {
            return 0.0;
        }
        linear_speed * self.curvature(pose, target)
    }
}

/// Pick the point on a polyline path that lies `lookahead` meters ahead of the
/// closest point to `pose` (walking forward along the path direction).
/// Returns the last point if the path ends before the full lookahead distance.
pub fn select_lookahead(pose: Pose2D, path: &[(f32, f32)], lookahead: f32) -> Option<(f32, f32)> {
    if path.is_empty() || !lookahead.is_finite() || lookahead <= 0.0 {
        return None;
    }
    if path.len() == 1 {
        return Some(path[0]);
    }
    // Find closest point on the polyline.
    let mut best_dist2 = f32::INFINITY;
    let mut best_seg = 0usize;
    let mut best_t = 0.0f32;
    for i in 0..path.len() - 1 {
        let (ax, ay) = path[i];
        let (bx, by) = path[i + 1];
        let (vx, vy) = (bx - ax, by - ay);
        let len2 = vx * vx + vy * vy;
        let t = if len2 > 1e-12 {
            (((pose.x - ax) * vx + (pose.y - ay) * vy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let px = ax + vx * t;
        let py = ay + vy * t;
        let d2 = (pose.x - px) * (pose.x - px) + (pose.y - py) * (pose.y - py);
        if d2 < best_dist2 {
            best_dist2 = d2;
            best_seg = i;
            best_t = t;
        }
    }

    // Walk forward from the projection point by `lookahead`.
    let mut remaining = lookahead;
    let (ax, ay) = path[best_seg];
    let (bx, by) = path[best_seg + 1];
    let (sx, sy) = (bx - ax, by - ay);
    let seg_len = math::sqrt(sx * sx + sy * sy);
    let to_end = (1.0 - best_t) * seg_len;
    if remaining <= to_end && seg_len > 1e-9 {
        let dir_x = (bx - ax) / seg_len;
        let dir_y = (by - ay) / seg_len;
        let traveled = best_t * seg_len + remaining;
        return Some((ax + dir_x * traveled, ay + dir_y * traveled));
    }
    remaining -= to_end;

    for i in (best_seg + 1)..(path.len() - 1) {
        let (ax, ay) = path[i];
        let (bx, by) = path[i + 1];
        let (sx, sy) = (bx - ax, by - ay);
        let len = math::sqrt(sx * sx + sy * sy);
        if len < 1e-9 {
            continue;
        }
        if remaining <= len {
            let r = remaining / len;
            return Some((ax + (bx - ax) * r, ay + (by - ay) * r));
        }
        remaining -= len;
    }
    path.last().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::FRAC_PI_2;

    #[test]
    fn robot_frame_transform() {
        let pose = Pose2D::new(1.0, 2.0, FRAC_PI_2);
        // Robot faces +y. Point 1m ahead is (1,3) => (1,0) in robot frame.
        let (x, y) = PurePursuit::to_robot_frame(pose, (1.0, 3.0));
        assert!((x - 1.0).abs() < 1e-5 && y.abs() < 1e-5);
        // Point to robot's left (+x world when facing +y? facing +y, left is -x) => (1,2) is left? dx=-1? Wait:
        // Facing +y, left is -x. Point (-? no: point (0,2) is to the left => robot y = +1).
        let (x2, y2) = PurePursuit::to_robot_frame(pose, (0.0, 2.0));
        assert!(x2.abs() < 1e-5 && (y2 - 1.0).abs() < 1e-5);
    }

    #[test]
    fn curvature_straight_and_turning_sign() {
        let pose = Pose2D::new(0.0, 0.0, 0.0);
        // Straight ahead x=2, y=0 => zero curvature.
        assert_eq!(PurePursuit::curvature_to_point(pose, (2.0, 0.0)), 0.0);
        // Target left (1,1): d2=2, kappa = 2*1/2 = 1.0 (left/CCW positive).
        let left = PurePursuit::curvature_to_point(pose, (1.0, 1.0));
        assert!((left - 1.0).abs() < 1e-5, "left={left}");
        // Target right (1,-1): negative curvature.
        let right = PurePursuit::curvature_to_point(pose, (1.0, -1.0));
        assert!((right + 1.0).abs() < 1e-5, "right={right}");
        // Target same point => 0.
        assert_eq!(PurePursuit::curvature_to_point(pose, (0.0, 0.0)), 0.0);

        let pp = PurePursuit::new(1.0);
        assert!((pp.angular_velocity(pose, (1.0, 1.0), 2.0) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn lookahead_on_straight_path() {
        let path = [(0.0, 0.0), (10.0, 0.0)];
        let pose = Pose2D::new(0.0, 0.0, 0.0);
        let p = select_lookahead(pose, &path, 1.5).unwrap();
        assert!((p.0 - 1.5).abs() < 1e-5 && p.1.abs() < 1e-5);

        // Offset laterally: projection still at x=2, lookahead advances to x=5.
        let pose = Pose2D::new(2.0, 0.7, 0.0);
        let p = select_lookahead(pose, &path, 3.0).unwrap();
        assert!((p.0 - 5.0).abs() < 1e-5 && p.1.abs() < 1e-5);

        // Near the end: clamps to last point.
        let pose = Pose2D::new(9.0, 0.0, 0.0);
        let p = select_lookahead(pose, &path, 5.0).unwrap();
        assert!((p.0 - 10.0).abs() < 1e-5);
    }

    #[test]
    fn lookahead_on_corner_walks_across_segments() {
        // L-shaped path: east then north.
        let path = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)];
        let pose = Pose2D::new(3.0, 0.0, 0.0);
        // Closest point (3,0), remaining to corner = 1; lookahead 2 => 1 north of corner.
        let p = select_lookahead(pose, &path, 2.0).unwrap();
        assert!((p.0 - 4.0).abs() < 1e-5, "p={p:?}");
        assert!((p.1 - 1.0).abs() < 1e-5, "p={p:?}");
    }

    #[test]
    fn lookahead_edge_cases() {
        let pose = Pose2D::default();
        assert!(select_lookahead(pose, &[], 1.0).is_none());
        assert!(select_lookahead(pose, &[(1.0, 1.0)], 0.0).is_none());
        assert_eq!(select_lookahead(pose, &[(1.0, 2.0)], 1.0), Some((1.0, 2.0)));
        assert_eq!(
            select_lookahead(pose, &[(0.0, 0.0), (0.0, 0.0)], 1.0),
            Some((0.0, 0.0))
        );
    }
}
