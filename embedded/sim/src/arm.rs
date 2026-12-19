//! Planar robot-arm kinematics: 2-link analytic FK/IK/Jacobian and a 3-link
//! arm with damped least-squares numerical IK.

use crate::math;

/// Two-link planar arm (revolute joints, link lengths `l1`, `l2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoLinkArm {
    pub l1: f32,
    pub l2: f32,
}

impl TwoLinkArm {
    pub fn new(l1: f32, l2: f32) -> Self {
        Self { l1, l2 }
    }

    fn valid(&self) -> bool {
        self.l1.is_finite() && self.l2.is_finite() && self.l1 > 0.0 && self.l2 > 0.0
    }

    pub fn max_reach(&self) -> f32 {
        self.l1 + self.l2
    }

    /// Minimum reachable radius (non-zero if links have different lengths).
    pub fn min_reach(&self) -> f32 {
        (self.l1 - self.l2).abs()
    }

    /// Forward kinematics: joint angles `[q1, q2]` (rad) -> end-effector `[x, y]` (m).
    pub fn forward(&self, q: [f32; 2]) -> [f32; 2] {
        if !self.valid() || !q[0].is_finite() || !q[1].is_finite() {
            return [0.0, 0.0];
        }
        let (s1, c1) = math::sin_cos(q[0]);
        let (s12, c12) = math::sin_cos(q[0] + q[1]);
        [self.l1 * c1 + self.l2 * c12, self.l1 * s1 + self.l2 * s12]
    }

    /// Analytic inverse kinematics for a planar target.
    /// `elbow_up` selects the `q2 <= 0` branch (sign convention documented by tests).
    pub fn inverse(&self, target: [f32; 2], elbow_up: bool) -> Option<[f32; 2]> {
        if !self.valid() || !target[0].is_finite() || !target[1].is_finite() {
            return None;
        }
        let (x, y) = (target[0], target[1]);
        let r2 = x * x + y * y;
        let denom = 2.0 * self.l1 * self.l2;
        if denom <= 0.0 {
            return None;
        }
        let mut c2 = (r2 - self.l1 * self.l1 - self.l2 * self.l2) / denom;
        // Allow tiny numerical overshoot at the workspace boundary.
        if c2 > 1.0 + 1e-4 || c2 < -1.0 - 1e-4 {
            return None;
        }
        c2 = c2.clamp(-1.0, 1.0);
        let s2 = math::sqrt((1.0 - c2 * c2).max(0.0));
        let q2_mag = math::atan2(s2, c2);
        let q2 = if elbow_up { -q2_mag } else { q2_mag };
        let (s2, c2) = math::sin_cos(q2);
        let q1 = math::atan2(y, x) - math::atan2(self.l2 * s2, self.l1 + self.l2 * c2);
        Some([q1, q2])
    }

    /// Geometric Jacobian `J` (2 rows: x, y; 2 cols: q1, q2).
    pub fn jacobian(&self, q: [f32; 2]) -> [[f32; 2]; 2] {
        if !self.valid() || !q[0].is_finite() || !q[1].is_finite() {
            return [[0.0; 2]; 2];
        }
        let (s1, c1) = math::sin_cos(q[0]);
        let (s12, c12) = math::sin_cos(q[0] + q[1]);
        // Rows: x then y; columns: q1 then q2.
        [
            [-self.l1 * s1 - self.l2 * s12, -self.l2 * s12],
            [self.l1 * c1 + self.l2 * c12, self.l2 * c12],
        ]
    }

    /// End-effector linear velocity `J(q) * qdot`.
    pub fn end_effector_velocity(&self, q: [f32; 2], qdot: [f32; 2]) -> [f32; 2] {
        let j = self.jacobian(q);
        [
            j[0][0] * qdot[0] + j[0][1] * qdot[1],
            j[1][0] * qdot[0] + j[1][1] * qdot[1],
        ]
    }
}

/// Three-link planar arm used to demonstrate numerical IK for redundant arms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreeLinkArm {
    pub links: [f32; 3],
}

impl ThreeLinkArm {
    pub fn new(l1: f32, l2: f32, l3: f32) -> Self {
        Self {
            links: [l1, l2, l3],
        }
    }

    fn valid(&self) -> bool {
        self.links.iter().all(|l| l.is_finite() && *l > 0.0)
    }

    pub fn forward(&self, q: [f32; 3]) -> [f32; 2] {
        if !self.valid() || q.iter().any(|v| !v.is_finite()) {
            return [0.0, 0.0];
        }
        let mut x = 0.0;
        let mut y = 0.0;
        let mut angle = 0.0;
        for (i, link) in self.links.iter().enumerate() {
            angle += q[i];
            let (s, c) = math::sin_cos(angle);
            x += link * c;
            y += link * s;
        }
        [x, y]
    }

    /// 2x3 Jacobian: `J[row][joint]`.
    pub fn jacobian(&self, q: [f32; 3]) -> [[f32; 3]; 2] {
        if !self.valid() || q.iter().any(|v| !v.is_finite()) {
            return [[0.0; 3]; 2];
        }
        let mut angles = [0.0f32; 3];
        let mut acc = 0.0;
        for i in 0..3 {
            acc += q[i];
            angles[i] = acc;
        }
        let mut j = [[0.0f32; 3]; 2];
        for joint in 0..3 {
            let mut dx = 0.0;
            let mut dy = 0.0;
            for k in joint..3 {
                let (s, c) = math::sin_cos(angles[k]);
                dx += -self.links[k] * s;
                dy += self.links[k] * c;
            }
            j[0][joint] = dx;
            j[1][joint] = dy;
        }
        j
    }

    pub fn velocity(&self, q: [f32; 3], qdot: [f32; 3]) -> [f32; 2] {
        let j = self.jacobian(q);
        let mut out = [0.0f32; 2];
        for row in 0..2 {
            for joint in 0..3 {
                out[row] += j[row][joint] * qdot[joint];
            }
        }
        out
    }

    /// Damped least-squares numerical IK from `seed_angles` toward `target`.
    /// Returns `Some(joint_angles)` when position error is below `tolerance`.
    pub fn solve_ik_dls(
        &self,
        target: [f32; 2],
        seed_angles: [f32; 3],
        max_iterations: usize,
        damping: f32,
        tolerance: f32,
        max_step_rad: f32,
    ) -> Option<[f32; 3]> {
        if !self.valid()
            || !target[0].is_finite()
            || !target[1].is_finite()
            || !damping.is_finite()
            || damping < 0.0
            || !tolerance.is_finite()
            || tolerance <= 0.0
            || !max_step_rad.is_finite()
            || max_step_rad <= 0.0
        {
            return None;
        }
        let mut q = seed_angles;
        if q.iter().any(|v| !v.is_finite()) {
            return None;
        }
        for _ in 0..max_iterations {
            let p = self.forward(q);
            let ex = target[0] - p[0];
            let ey = target[1] - p[1];
            let err = math::sqrt(ex * ex + ey * ey);
            if err <= tolerance {
                return Some(q);
            }
            let j = self.jacobian(q);
            // A = J J^T + lambda^2 I (2x2)
            let a00 = j[0][0] * j[0][0] + j[0][1] * j[0][1] + j[0][2] * j[0][2] + damping * damping;
            let a01 = j[0][0] * j[1][0] + j[0][1] * j[1][1] + j[0][2] * j[1][2];
            let a11 = j[1][0] * j[1][0] + j[1][1] * j[1][1] + j[1][2] * j[1][2] + damping * damping;
            let det = a00 * a11 - a01 * a01;
            if !det.is_finite() || det.abs() <= 1e-12 {
                return None;
            }
            let y0 = (a11 * ex - a01 * ey) / det;
            let y1 = (-a01 * ex + a00 * ey) / det;
            let mut dq = [0.0f32; 3];
            for joint in 0..3 {
                dq[joint] = j[0][joint] * y0 + j[1][joint] * y1;
            }
            let max_dq = dq
                .iter()
                .fold(0.0f32, |m, v| if v.abs() > m { v.abs() } else { m });
            let scale = if max_dq > max_step_rad {
                max_step_rad / max_dq
            } else {
                1.0
            };
            for joint in 0..3 {
                q[joint] += dq[joint] * scale;
            }
        }
        let p = self.forward(q);
        let ex = target[0] - p[0];
        let ey = target[1] - p[1];
        if math::sqrt(ex * ex + ey * ey) <= tolerance {
            Some(q)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::FRAC_PI_2;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn two_link_fk_ik_roundtrip_both_elbows() {
        let arm = TwoLinkArm::new(0.5, 0.4);
        for &q in &[[0.3, 0.7], [1.0, -0.5], [0.0, 0.4], [-1.2, 0.9]] {
            let target = arm.forward(q);
            for elbow_up in [true, false] {
                let sol = arm.inverse(target, elbow_up).expect("reachable");
                let p = arm.forward(sol);
                assert!(approx(p[0], target[0]), "x {p:?} vs {target:?}");
                assert!(approx(p[1], target[1]), "y {p:?} vs {target:?}");
            }
        }
    }

    #[test]
    fn two_link_elbow_branches_differ_in_q2_sign() {
        let arm = TwoLinkArm::new(0.5, 0.4);
        let target = [0.5, 0.2];
        let up = arm.inverse(target, true).unwrap();
        let down = arm.inverse(target, false).unwrap();
        assert!(up[1] <= 0.0);
        assert!(down[1] >= 0.0);
        assert!(approx(up[1], -down[1]));
    }

    #[test]
    fn two_link_unreachable_and_invalid() {
        let arm = TwoLinkArm::new(0.5, 0.4);
        assert!(arm.inverse([2.0, 0.0], true).is_none());
        assert!(arm.inverse([f32::NAN, 0.0], true).is_none());
        let bad = TwoLinkArm::new(0.0, 0.4);
        assert_eq!(bad.forward([0.1, 0.2]), [0.0, 0.0]);
        assert!(bad.inverse([0.1, 0.2], true).is_none());
        assert!((arm.max_reach() - 0.9).abs() < 1e-6);
        assert!((arm.min_reach() - 0.1).abs() < 1e-6);
    }

    #[test]
    fn two_link_jacobian_matches_finite_difference() {
        let arm = TwoLinkArm::new(0.6, 0.35);
        let q = [0.4, -0.8];
        let j = arm.jacobian(q);
        let eps = 1e-3f32;
        let p1 = arm.forward([q[0] + eps, q[1]]);
        let p0 = arm.forward([q[0] - eps, q[1]]);
        let dx_dq1 = (p1[0] - p0[0]) / (2.0 * eps);
        let dy_dq1 = (p1[1] - p0[1]) / (2.0 * eps);
        let p1 = arm.forward([q[0], q[1] + eps]);
        let p0 = arm.forward([q[0], q[1] - eps]);
        let dx_dq2 = (p1[0] - p0[0]) / (2.0 * eps);
        let dy_dq2 = (p1[1] - p0[1]) / (2.0 * eps);
        assert!((j[0][0] - dx_dq1).abs() < 1e-3);
        assert!((j[1][0] - dy_dq1).abs() < 1e-3);
        assert!((j[0][1] - dx_dq2).abs() < 1e-3);
        assert!((j[1][1] - dy_dq2).abs() < 1e-3);

        let qdot = [0.7, -0.2];
        let v = arm.end_effector_velocity(q, qdot);
        assert!(approx(v[0], j[0][0] * qdot[0] + j[0][1] * qdot[1]));
        assert!(approx(v[1], j[1][0] * qdot[0] + j[1][1] * qdot[1]));
    }

    #[test]
    fn three_link_forward_jacobian_and_dls() {
        let arm = ThreeLinkArm::new(0.4, 0.3, 0.2);
        // Straight arm points along +x.
        let p = arm.forward([0.0, 0.0, 0.0]);
        assert!(approx(p[0], 0.9) && approx(p[1], 0.0));
        // Quarter turn: all links along +y.
        let p = arm.forward([FRAC_PI_2, 0.0, 0.0]);
        assert!(approx(p[0], 0.0) && approx(p[1], 0.9));

        let q = [0.2, 0.5, -0.3];
        let j = arm.jacobian(q);
        let eps = 1e-3f32;
        for joint in 0..3 {
            let mut qp = q;
            let mut qm = q;
            qp[joint] += eps;
            qm[joint] -= eps;
            let pp = arm.forward(qp);
            let pm = arm.forward(qm);
            assert!((j[0][joint] - (pp[0] - pm[0]) / (2.0 * eps)).abs() < 1e-3);
            assert!((j[1][joint] - (pp[1] - pm[1]) / (2.0 * eps)).abs() < 1e-3);
        }
        let qdot = [0.1, -0.2, 0.3];
        let v = arm.velocity(q, qdot);
        let expect = [
            j[0][0] * qdot[0] + j[0][1] * qdot[1] + j[0][2] * qdot[2],
            j[1][0] * qdot[0] + j[1][1] * qdot[1] + j[1][2] * qdot[2],
        ];
        assert!(approx(v[0], expect[0]) && approx(v[1], expect[1]));

        let target = [0.45, 0.25];
        let sol = arm
            .solve_ik_dls(target, [0.1, 0.2, 0.1], 500, 0.05, 1e-3, 0.2)
            .expect("reachable target");
        let reached = arm.forward(sol);
        assert!((reached[0] - target[0]).abs() < 2e-3);
        assert!((reached[1] - target[1]).abs() < 2e-3);
    }

    #[test]
    fn three_link_unreachable_and_invalid_dls() {
        let arm = ThreeLinkArm::new(0.2, 0.2, 0.2);
        // Max reach is 0.6; target far outside fails.
        assert!(arm
            .solve_ik_dls([5.0, 0.0], [0.0, 0.0, 0.0], 50, 0.1, 1e-3, 0.1)
            .is_none());
        assert!(arm
            .solve_ik_dls([0.2, 0.1], [0.0, 0.0, 0.0], 50, -1.0, 1e-3, 0.1)
            .is_none());
        assert_eq!(
            ThreeLinkArm::new(0.0, 0.2, 0.2).forward([0.0; 3]),
            [0.0, 0.0]
        );
    }
}
