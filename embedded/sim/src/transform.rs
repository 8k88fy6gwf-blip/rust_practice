//! 3D vector and quaternion math for orientation/frames.
//!
//! Conventions: right-handed frames, Hamilton quaternion with scalar first
//! `(w, x, y, z)`, active rotations (`q * v * q*` rotates `v` in the fixed
//! parent frame), Euler conversion `from_euler_zyx(yaw, pitch, roll)` =
//! `Rz(yaw) * Ry(pitch) * Rx(roll)` (intrinsic yaw-pitch-roll / ROS RPY order).

use crate::math;
use core::f32::consts::FRAC_PI_2;

/// 3D vector (used for both points and directions; transforms are applied by caller).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        math::sqrt(self.length_squared())
    }

    pub fn scaled(self, s: f32) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    /// Returns `None` for zero/non-finite vectors.
    pub fn normalized(self) -> Option<Self> {
        let len = self.length();
        if len > 1e-12 && len.is_finite() {
            Some(self.scaled(1.0 / len))
        } else {
            None
        }
    }
}

/// Unit quaternion representing an orientation (Hamilton, scalar-first).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::identity()
    }
}

impl Quat {
    pub const fn identity() -> Self {
        Self {
            w: 1.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub const fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Self { w, x, y, z }
    }

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Option<Self> {
        if !angle.is_finite() {
            return None;
        }
        let axis = axis.normalized()?;
        let half = angle * 0.5;
        let s = math::sin(half);
        Some(Self {
            w: math::cos(half),
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
        })
    }

    /// `Rz(yaw) * Ry(pitch) * Rx(roll)` in radians.
    pub fn from_euler_zyx(yaw: f32, pitch: f32, roll: f32) -> Option<Self> {
        if !yaw.is_finite() || !pitch.is_finite() || !roll.is_finite() {
            return None;
        }
        let (sy, cy) = math::sin_cos(yaw * 0.5);
        let (sp, cp) = math::sin_cos(pitch * 0.5);
        let (sr, cr) = math::sin_cos(roll * 0.5);
        let qz = Self::new(cy, 0.0, 0.0, sy);
        let qy = Self::new(cp, 0.0, sp, 0.0);
        let qx = Self::new(cr, sr, 0.0, 0.0);
        Some((qz * qy * qx).normalize().unwrap_or_default())
    }

    /// Extract `(yaw, pitch, roll)` radians for `Rz(yaw) * Ry(pitch) * Rx(roll)`.
    /// At/near pitch = ±pi/2 (gimbal lock), yaw is set to 0 and roll absorbs the rotation.
    pub fn to_euler_zyx(self) -> (f32, f32, f32) {
        let q = self.normalize().unwrap_or_default();
        let sinp = (2.0 * (q.w * q.y - q.z * q.x)).clamp(-1.0, 1.0);
        if sinp.abs() < 0.999_999 {
            let pitch = math::asin(sinp);
            let yaw = math::atan2(
                2.0 * (q.w * q.z + q.x * q.y),
                1.0 - 2.0 * (q.y * q.y + q.z * q.z),
            );
            let roll = math::atan2(
                2.0 * (q.w * q.x + q.y * q.z),
                1.0 - 2.0 * (q.x * q.x + q.y * q.y),
            );
            (yaw, pitch, roll)
        } else {
            let pitch = if sinp >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
            let roll = math::atan2(
                2.0 * (q.w * q.x + q.y * q.z),
                1.0 - 2.0 * (q.x * q.x + q.y * q.y),
            );
            (0.0, pitch, roll)
        }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.w * other.w + self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn length(self) -> f32 {
        math::sqrt(self.dot(self))
    }

    pub fn normalize(self) -> Option<Self> {
        let len = self.length();
        if len > 1e-12 && len.is_finite() {
            let inv = 1.0 / len;
            Some(Self {
                w: self.w * inv,
                x: self.x * inv,
                y: self.y * inv,
                z: self.z * inv,
            })
        } else {
            None
        }
    }

    pub fn conjugate(self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    /// Inverse quaternion (works for non-unit too; returns identity for zero).
    pub fn inverse(self) -> Self {
        let n2 = self.dot(self);
        if n2 > 1e-12 && n2.is_finite() {
            let inv = 1.0 / n2;
            Self {
                w: self.w * inv,
                x: -self.x * inv,
                y: -self.y * inv,
                z: -self.z * inv,
            }
        } else {
            Self::identity()
        }
    }

    /// Rotate `v` by this quaternion (normalizes internally as a safeguard).
    pub fn rotate_vec(self, v: Vec3) -> Vec3 {
        let q = self.normalize().unwrap_or_default();
        let qv = Vec3::new(q.x, q.y, q.z);
        let t = qv.cross(v).scaled(2.0);
        Vec3::new(
            v.x + q.w * t.x + qv.cross(t).x,
            v.y + q.w * t.y + qv.cross(t).y,
            v.z + q.w * t.z + qv.cross(t).z,
        )
    }

    /// Spherical linear interpolation along the shortest arc; `t` clamped to `[0, 1]`.
    pub fn slerp(a: Self, b: Self, t: f32) -> Self {
        let a = a.normalize().unwrap_or_default();
        let mut b = b.normalize().unwrap_or_default();
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut dot = a.dot(b);
        if dot < 0.0 {
            b = Self::new(-b.w, -b.x, -b.y, -b.z);
            dot = -dot;
        }
        if dot > 0.999_5 {
            let out = Self::new(
                a.w + t * (b.w - a.w),
                a.x + t * (b.x - a.x),
                a.y + t * (b.y - a.y),
                a.z + t * (b.z - a.z),
            );
            return out.normalize().unwrap_or(a);
        }
        let theta0 = math::acos(dot.clamp(-1.0, 1.0));
        let sin0 = math::sin(theta0);
        if sin0.abs() < 1e-6 {
            return a;
        }
        let s0 = math::sin((1.0 - t) * theta0) / sin0;
        let s1 = math::sin(t * theta0) / sin0;
        let out = Self::new(
            a.w * s0 + b.w * s1,
            a.x * s0 + b.x * s1,
            a.y * s0 + b.y * s1,
            a.z * s0 + b.z * s1,
        );
        out.normalize().unwrap_or(a)
    }
}

impl core::ops::Mul for Quat {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::PI;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn approx_vec(a: Vec3, b: Vec3) -> bool {
        approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
    }

    #[test]
    fn identity_rotation() {
        let q = Quat::identity();
        let v = Vec3::new(1.0, 2.0, 3.0);
        assert!(approx_vec(q.rotate_vec(v), v));
    }

    #[test]
    fn rotate_about_z_90_degrees() {
        let q = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), PI / 2.0).unwrap();
        let r = q.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx_vec(r, Vec3::new(0.0, 1.0, 0.0)), "r={r:?}");
        let r2 = q.rotate_vec(Vec3::new(0.0, 1.0, 0.0));
        assert!(approx_vec(r2, Vec3::new(-1.0, 0.0, 0.0)), "r2={r2:?}");
    }

    #[test]
    fn composition_order_and_inverse() {
        let qz = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), PI / 2.0).unwrap();
        let qx = Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), PI / 2.0).unwrap();
        // qz * qx applies qx then qz: local x -> x -> y; local z -> -y -> x? compute via rotate.
        let q = qz * qx;
        let v = Vec3::new(0.0, 1.0, 0.0);
        // qx rotates y->z, then qz leaves z unchanged.
        assert!(approx_vec(q.rotate_vec(v), Vec3::new(0.0, 0.0, 1.0)));
        let back = q * q.inverse();
        assert!(approx(back.w, 1.0));
        assert!(approx_vec(back.rotate_vec(v), v));
    }

    #[test]
    fn euler_zyx_conventions_and_roundtrip() {
        let yaw = 0.7f32;
        let pitch = -0.4f32;
        let roll = 0.3f32;
        let q = Quat::from_euler_zyx(yaw, pitch, roll).unwrap();
        let (y2, p2, r2) = q.to_euler_zyx();
        assert!(approx(y2, yaw), "yaw {y2} vs {yaw}");
        assert!(approx(p2, pitch), "pitch {p2} vs {pitch}");
        assert!(approx(r2, roll), "roll {r2} vs {roll}");

        // Pure yaw rotates x -> y at 90 degrees.
        let qyaw = Quat::from_euler_zyx(PI / 2.0, 0.0, 0.0).unwrap();
        assert!(approx_vec(
            qyaw.rotate_vec(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        // Pure roll about x rotates y -> z.
        let qroll = Quat::from_euler_zyx(0.0, 0.0, PI / 2.0).unwrap();
        assert!(approx_vec(
            qroll.rotate_vec(Vec3::new(0.0, 1.0, 0.0)),
            Vec3::new(0.0, 0.0, 1.0)
        ));
    }

    #[test]
    fn slerp_interpolates_shortest_path_and_endpoints() {
        let a = Quat::identity();
        let b = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), PI / 2.0).unwrap();
        let start = Quat::slerp(a, b, 0.0);
        let end = Quat::slerp(a, b, 1.0);
        assert!(approx_vec(
            start.rotate_vec(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(1.0, 0.0, 0.0)
        ));
        assert!(approx_vec(
            end.rotate_vec(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        let mid = Quat::slerp(a, b, 0.5);
        let v = mid.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        let h = (0.5f32).sqrt();
        assert!(approx_vec(v, Vec3::new(h, h, 0.0)), "v={v:?}");
        assert!(approx(mid.length(), 1.0));

        // Shortest path: slerp(q, -q, 0.5) stays near q, not a long spin.
        let neg = Quat::new(-b.w, -b.x, -b.y, -b.z);
        let m2 = Quat::slerp(b, neg, 0.5);
        assert!(approx(m2.length(), 1.0));
        let v2 = m2.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx_vec(v2, Vec3::new(0.0, 1.0, 0.0)));
    }

    #[test]
    fn normalization_and_invalid_inputs() {
        assert!(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 0.0), 1.0).is_none());
        assert!(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), f32::NAN).is_none());
        assert!(Quat::new(0.0, 0.0, 0.0, 0.0).normalize().is_none());
        let q = Quat::new(2.0, 0.0, 0.0, 0.0).normalize().unwrap();
        assert!(approx(q.w, 1.0));

        // Repeated multiplication without normalization drifts; normalize restores unit length.
        let step = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), 0.01).unwrap();
        let mut q = Quat::identity();
        for _ in 0..10_000 {
            q = (q * step).normalize().unwrap();
        }
        assert!(approx(q.length(), 1.0));
        let expected_angle = 100.0f32;
        let (yaw, _, _) = q.to_euler_zyx();
        let diff = crate::kinematics::wrap_to_pi(yaw - expected_angle);
        assert!(diff.abs() < 1e-2, "yaw={yaw}, diff={diff}");
    }
}
