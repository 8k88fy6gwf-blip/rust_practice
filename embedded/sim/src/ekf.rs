//! 3-state pose Extended Kalman Filter `[x, y, theta]` for a differential-drive
//! robot. Prediction uses the body-twist motion model; measurements update
//! position `(x, y)` and/or yaw with wrapped innovations.

use crate::kinematics::{wrap_to_pi, Pose2D};
use crate::math;

type Mat3 = [[f32; 3]; 3];

/// Pose EKF with 3x3 covariance.
#[derive(Debug, Clone, Copy)]
pub struct PoseEkf {
    pose: Pose2D,
    p: Mat3,
    q: [f32; 3],
    r_pos: f32,
}

impl PoseEkf {
    /// `initial_std`, `process_noise_std` per axis (m, m, rad) for `sqrt(Q*dt)`;
    /// `position_measurement_std` in meters (x and y equally).
    /// Standard deviations are squared internally; negative/NaN values are clamped/zeroed.
    pub fn new(
        initial_pose: Pose2D,
        initial_std: [f32; 3],
        process_noise_std: [f32; 3],
        position_measurement_std: f32,
    ) -> Self {
        let sq = |v: f32| {
            if v.is_finite() && v > 0.0 {
                v * v
            } else {
                0.0
            }
        };
        let p = [
            [sq(initial_std[0]), 0.0, 0.0],
            [0.0, sq(initial_std[1]), 0.0],
            [0.0, 0.0, sq(initial_std[2])],
        ];
        let q = [
            sq(process_noise_std[0]),
            sq(process_noise_std[1]),
            sq(process_noise_std[2]),
        ];
        let r_pos = sq(position_measurement_std);
        Self {
            pose: Pose2D {
                x: if initial_pose.x.is_finite() {
                    initial_pose.x
                } else {
                    0.0
                },
                y: if initial_pose.y.is_finite() {
                    initial_pose.y
                } else {
                    0.0
                },
                theta: wrap_to_pi(initial_pose.theta),
            },
            p,
            q,
            r_pos: if r_pos > 0.0 { r_pos } else { 1e-6 },
        }
    }

    pub fn pose(&self) -> Pose2D {
        self.pose
    }

    pub fn covariance(&self) -> Mat3 {
        self.p
    }

    /// Predict using body linear velocity `v` (m/s) and angular velocity `omega`
    /// (rad/s) over `dt` seconds.
    pub fn predict(&mut self, v: f32, omega: f32, dt: f32) {
        if !v.is_finite() || !omega.is_finite() || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let theta = self.pose.theta;
        let mid = theta + 0.5 * omega * dt;
        let (s, c) = math::sin_cos(mid);
        let dx = v * c * dt;
        let dy = v * s * dt;
        self.pose.x += dx;
        self.pose.y += dy;
        self.pose.theta = wrap_to_pi(theta + omega * dt);

        // Jacobian with respect to [x, y, theta].
        let f: Mat3 = [
            [1.0, 0.0, -v * s * dt],
            [0.0, 1.0, v * c * dt],
            [0.0, 0.0, 1.0],
        ];
        let mut fp = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                let mut sum = 0.0;
                for k in 0..3 {
                    sum += f[i][k] * self.p[k][j];
                }
                fp[i][j] = sum;
            }
        }
        let mut new_p = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                let mut sum = 0.0;
                for k in 0..3 {
                    sum += fp[i][k] * f[j][k];
                }
                new_p[i][j] = sum;
            }
        }
        new_p[0][0] += self.q[0] * dt;
        new_p[1][1] += self.q[1] * dt;
        new_p[2][2] += self.q[2] * dt;
        self.p = new_p;
    }

    /// Measurement update with absolute position `(x_meas, y_meas)` (m).
    pub fn update_position(&mut self, x_meas: f32, y_meas: f32) {
        if !x_meas.is_finite() || !y_meas.is_finite() {
            return;
        }
        let y0 = x_meas - self.pose.x;
        let y1 = y_meas - self.pose.y;

        // S = P[0..2, 0..2] + R (2x2)
        let s00 = self.p[0][0] + self.r_pos;
        let s01 = self.p[0][1];
        let s11 = self.p[1][1] + self.r_pos;
        let det = s00 * s11 - s01 * s01;
        if !det.is_finite() || det.abs() <= 1e-12 {
            return;
        }
        let inv00 = s11 / det;
        let inv01 = -s01 / det;
        let inv11 = s00 / det;

        // K = P[:, 0..2] * S^-1 (3x2)
        let mut k = [[0.0f32; 2]; 3];
        for i in 0..3 {
            let p00 = self.p[i][0];
            let p01 = self.p[i][1];
            k[i][0] = p00 * inv00 + p01 * inv01;
            k[i][1] = p00 * inv01 + p01 * inv11;
        }
        self.pose.x += k[0][0] * y0 + k[0][1] * y1;
        self.pose.y += k[1][0] * y0 + k[1][1] * y1;
        self.pose.theta = wrap_to_pi(self.pose.theta + k[2][0] * y0 + k[2][1] * y1);

        // P = (I - K H) P, where H selects rows 0,1.
        let mut new_p = self.p;
        for i in 0..3 {
            for j in 0..3 {
                new_p[i][j] = self.p[i][j] - k[i][0] * self.p[0][j] - k[i][1] * self.p[1][j];
            }
        }
        // Keep covariance symmetric despite float rounding.
        for i in 0..3 {
            for j in i + 1..3 {
                let v = 0.5 * (new_p[i][j] + new_p[j][i]);
                new_p[i][j] = v;
                new_p[j][i] = v;
            }
        }
        self.p = new_p;
    }

    /// Scalar update with absolute yaw measurement (rad) and variance `variance`.
    pub fn update_yaw(&mut self, yaw_meas: f32, variance: f32) {
        if !yaw_meas.is_finite() || !variance.is_finite() || variance <= 0.0 {
            return;
        }
        let innov = wrap_to_pi(yaw_meas - self.pose.theta);
        let s = self.p[2][2] + variance;
        if !s.is_finite() || s <= 0.0 {
            return;
        }
        let mut k = [0.0f32; 3];
        for i in 0..3 {
            k[i] = self.p[i][2] / s;
        }
        self.pose.x += k[0] * innov;
        self.pose.y += k[1] * innov;
        self.pose.theta = wrap_to_pi(self.pose.theta + k[2] * innov);
        let mut new_p = self.p;
        for i in 0..3 {
            for j in 0..3 {
                new_p[i][j] = self.p[i][j] - k[i] * self.p[2][j];
            }
        }
        for i in 0..3 {
            for j in i + 1..3 {
                let v = 0.5 * (new_p[i][j] + new_p[j][i]);
                new_p[i][j] = v;
                new_p[j][i] = v;
            }
        }
        self.p = new_p;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::Lcg;
    use core::f32::consts::PI;

    #[test]
    fn predict_straight_and_turn() {
        let mut ekf = PoseEkf::new(Pose2D::default(), [0.01; 3], [0.0; 3], 0.1);
        ekf.predict(1.0, 0.0, 2.0);
        let p = ekf.pose();
        assert!((p.x - 2.0).abs() < 1e-4 && p.y.abs() < 1e-4 && p.theta.abs() < 1e-4);
        ekf.predict(0.0, PI / 2.0, 1.0);
        let p = ekf.pose();
        assert!((p.x - 2.0).abs() < 1e-4 && p.y.abs() < 1e-4);
        assert!((p.theta - PI / 2.0).abs() < 1e-4);
        ekf.predict(1.0, 0.0, 1.0);
        let p = ekf.pose();
        assert!((p.x - 2.0).abs() < 1e-3, "x={}", p.x);
        assert!((p.y - 1.0).abs() < 1e-3, "y={}", p.y);
    }

    #[test]
    fn position_update_pulls_estimate_and_reduces_covariance() {
        let mut ekf = PoseEkf::new(Pose2D::default(), [1.0, 1.0, 0.2], [0.0; 3], 0.1);
        let p0 = ekf.covariance()[0][0];
        ekf.update_position(2.0, 0.0);
        assert!(ekf.pose().x > 1.0 && ekf.pose().x < 2.0);
        assert!(ekf.covariance()[0][0] < p0);
        for _ in 0..20 {
            ekf.update_position(2.0, 0.0);
        }
        let p = ekf.pose();
        assert!((p.x - 2.0).abs() < 0.05, "x={}", p.x);
        assert!(p.y.abs() < 0.05, "y={}", p.y);
        assert!(ekf.covariance()[0][0] < 0.01);
    }

    #[test]
    fn yaw_update_handles_wrap_around() {
        let mut ekf = PoseEkf::new(
            Pose2D::new(0.0, 0.0, PI - 0.1),
            [0.1, 0.1, 1.0],
            [0.0; 3],
            0.1,
        );
        let meas = -PI + 0.05; // equivalent to PI + 0.05, close across the wrap.
        ekf.update_yaw(meas, 0.01);
        let err = wrap_to_pi(ekf.pose().theta - meas).abs();
        assert!(err < 0.1, "err={err}");
        for _ in 0..20 {
            ekf.update_yaw(meas, 0.01);
        }
        let err = wrap_to_pi(ekf.pose().theta - meas).abs();
        assert!(err < 0.04, "err={err}");
    }

    #[test]
    fn tracks_circle_with_noisy_position_measurements() {
        let mut ekf = PoseEkf::new(Pose2D::default(), [0.5, 0.5, 0.2], [0.05, 0.05, 0.02], 0.15);
        let mut rng = Lcg::new(2024);
        let mut true_pose = Pose2D::default();
        let v = 0.5f32;
        let omega = 0.4f32;
        let dt = 0.05f32;
        let mut max_err = 0.0f32;
        for i in 0..400 {
            // Ground-truth arc integration (same kinematic model).
            let theta = true_pose.theta;
            let mid = theta + 0.5 * omega * dt;
            true_pose.x += v * math::cos(mid) * dt;
            true_pose.y += v * math::sin(mid) * dt;
            true_pose.theta = wrap_to_pi(theta + omega * dt);
            ekf.predict(v, omega, dt);
            if i % 5 == 0 {
                ekf.update_position(
                    true_pose.x + rng.gaussian(0.0, 0.15),
                    true_pose.y + rng.gaussian(0.0, 0.15),
                );
                ekf.update_yaw(true_pose.theta + rng.gaussian(0.0, 0.08), 0.08 * 0.08);
            }
            let e = ekf.pose();
            let err = math::sqrt(
                (e.x - true_pose.x) * (e.x - true_pose.x)
                    + (e.y - true_pose.y) * (e.y - true_pose.y),
            );
            max_err = max_err.max(err);
        }
        let final_err = {
            let e = ekf.pose();
            math::sqrt(
                (e.x - true_pose.x) * (e.x - true_pose.x)
                    + (e.y - true_pose.y) * (e.y - true_pose.y),
            )
        };
        assert!(final_err < 0.15, "final_err={final_err}");
        assert!(max_err < 0.5, "max_err={max_err}");
    }

    #[test]
    fn invalid_inputs_are_ignored() {
        let mut ekf = PoseEkf::new(Pose2D::default(), [1.0; 3], [0.01; 3], 0.1);
        ekf.predict(f32::NAN, 0.0, 0.1);
        ekf.predict(1.0, 0.0, 0.0);
        ekf.update_position(f32::NAN, 0.0);
        ekf.update_yaw(0.5, 0.0);
        let p = ekf.pose();
        assert!(p.x.is_finite() && p.y.is_finite() && p.theta.is_finite());
        assert_eq!(p.x, 0.0);
    }
}
