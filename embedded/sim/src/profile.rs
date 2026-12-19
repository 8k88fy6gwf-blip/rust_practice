//! Trapezoidal / triangular velocity profile for point-to-point moves.
//!
//! Useful for steppers/servos/arm joints and smoothing linear/angular setpoints
//! under acceleration limits. Signed distances are supported.

use crate::math;

/// Precomputed trapezoidal/triangular profile from `0` to `distance`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrapezoidalProfile {
    signed_distance: f32,
    max_velocity: f32,
    max_acceleration: f32,
    accel_time: f32,
    flat_time: f32,
    total_time: f32,
    peak_velocity: f32,
    triangular: bool,
}

impl TrapezoidalProfile {
    /// Build a profile. Returns `None` if limits are non-positive/non-finite.
    /// A zero distance yields a valid zero-duration profile.
    pub fn new(distance: f32, max_velocity: f32, max_acceleration: f32) -> Option<Self> {
        if !distance.is_finite()
            || !max_velocity.is_finite()
            || !max_acceleration.is_finite()
            || max_velocity <= 0.0
            || max_acceleration <= 0.0
        {
            return None;
        }
        let d = distance.abs();
        if d == 0.0 {
            return Some(Self {
                signed_distance: 0.0,
                max_velocity,
                max_acceleration,
                accel_time: 0.0,
                flat_time: 0.0,
                total_time: 0.0,
                peak_velocity: 0.0,
                triangular: false,
            });
        }
        let v_peak = math::sqrt(max_acceleration * d).min(max_velocity);
        let accel_time = v_peak / max_acceleration;
        let dist_accel = 0.5 * max_acceleration * accel_time * accel_time;
        let dist_flat = (d - 2.0 * dist_accel).max(0.0);
        let flat_time = dist_flat / v_peak;
        let total_time = 2.0 * accel_time + flat_time;
        let triangular = v_peak < max_velocity - 1e-6;
        Some(Self {
            signed_distance: distance,
            max_velocity,
            max_acceleration,
            accel_time,
            flat_time,
            total_time,
            peak_velocity: v_peak,
            triangular,
        })
    }

    pub fn distance(&self) -> f32 {
        self.signed_distance
    }

    pub fn duration(&self) -> f32 {
        self.total_time
    }

    pub fn peak_velocity(&self) -> f32 {
        self.peak_velocity
    }

    pub fn is_triangular(&self) -> bool {
        self.triangular
    }

    /// Sample `(position, velocity, acceleration)` at time `t` seconds.
    /// Clamps `t` into `[0, duration]`; NaN returns `(0, 0, 0)`.
    pub fn sample(&self, t: f32) -> (f32, f32, f32) {
        if t.is_nan() || self.total_time <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        if t <= 0.0 {
            let sign = self.sign();
            return (0.0, 0.0, sign * self.max_acceleration);
        }
        if t >= self.total_time {
            return (self.signed_distance, 0.0, 0.0);
        }
        let sign = self.sign();
        let a = self.max_acceleration;
        let vp = self.peak_velocity;
        let d_acc = 0.5 * a * self.accel_time * self.accel_time;
        let (pos, vel, acc) = if t < self.accel_time {
            (0.5 * a * t * t, a * t, a)
        } else if t < self.accel_time + self.flat_time {
            let tp = t - self.accel_time;
            (d_acc + vp * tp, vp, 0.0)
        } else {
            let td = t - self.accel_time - self.flat_time;
            let pos = d_acc + vp * self.flat_time + vp * td - 0.5 * a * td * td;
            let vel = (vp - a * td).max(0.0);
            (pos, vel, -a)
        };
        (sign * pos, sign * vel, sign * acc)
    }

    fn sign(&self) -> f32 {
        if self.signed_distance < 0.0 {
            -1.0
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trapezoid_reaches_max_velocity_and_target() {
        let p = TrapezoidalProfile::new(10.0, 1.0, 1.0).unwrap();
        // v_peak = min(1, sqrt(10)) = 1; t_acc = 1; dist_acc = 0.5 each; flat = 9 s.
        assert!(!p.is_triangular());
        assert!((p.peak_velocity() - 1.0).abs() < 1e-5);
        assert!((p.duration() - 11.0).abs() < 1e-4);
        assert_eq!(p.sample(11.0), (10.0, 0.0, 0.0));
        assert_eq!(p.sample(20.0), (10.0, 0.0, 0.0));

        let (pos, vel, acc) = p.sample(0.5);
        assert!((pos - 0.125).abs() < 1e-4, "pos={pos}");
        assert!((vel - 0.5).abs() < 1e-4, "vel={vel}");
        assert!((acc - 1.0).abs() < 1e-5);

        let (pos, vel, acc) = p.sample(5.0);
        assert!((pos - 4.5).abs() < 1e-4, "pos={pos}");
        assert!((vel - 1.0).abs() < 1e-5);
        assert_eq!(acc, 0.0);
    }

    #[test]
    fn short_move_is_triangular() {
        let p = TrapezoidalProfile::new(0.5, 1.0, 1.0).unwrap();
        assert!(p.is_triangular());
        let vp = 0.5f32.sqrt();
        assert!((p.peak_velocity() - vp).abs() < 1e-5);
        assert!(p.duration() < 2.0);
        assert_eq!(p.sample(p.duration()), (0.5, 0.0, 0.0));
        // Midpoint velocity is near peak (tiny flat time zero).
        let (_, vel, _) = p.sample(p.duration() * 0.5);
        assert!((vel - vp).abs() < 1e-3, "vel={vel} peak={vp}");
    }

    #[test]
    fn negative_distance_mirrors_signs() {
        let pos = TrapezoidalProfile::new(2.0, 1.0, 2.0).unwrap();
        let neg = TrapezoidalProfile::new(-2.0, 1.0, 2.0).unwrap();
        assert!((pos.duration() - neg.duration()).abs() < 1e-5);
        for i in 0..=100 {
            let t = pos.duration() * i as f32 / 100.0;
            let (p1, v1, a1) = pos.sample(t);
            let (p2, v2, a2) = neg.sample(t);
            assert!((p1 + p2).abs() < 1e-3);
            assert!((v1 + v2).abs() < 1e-3);
            assert!((a1 + a2).abs() < 1e-3);
        }
    }

    #[test]
    fn limits_respected_across_samples() {
        let p = TrapezoidalProfile::new(3.0, 0.8, 1.5).unwrap();
        let steps = 5000;
        let mut prev = 0.0;
        for i in 0..=steps {
            let t = p.duration() * i as f32 / steps as f32;
            let (pos, vel, acc) = p.sample(t);
            assert!(vel.abs() <= 0.8 + 1e-4);
            assert!(acc.abs() <= 1.5 + 1e-4);
            assert!(pos >= prev - 1e-5);
            prev = pos;
        }
        assert!((prev - 3.0).abs() < 1e-4);
    }

    #[test]
    fn zero_and_invalid_profiles() {
        let z = TrapezoidalProfile::new(0.0, 1.0, 1.0).unwrap();
        assert_eq!(z.duration(), 0.0);
        assert_eq!(z.sample(0.0), (0.0, 0.0, 0.0));
        assert!(TrapezoidalProfile::new(1.0, 0.0, 1.0).is_none());
        assert!(TrapezoidalProfile::new(1.0, 1.0, -1.0).is_none());
        assert!(TrapezoidalProfile::new(f32::NAN, 1.0, 1.0).is_none());
        let p = TrapezoidalProfile::new(1.0, 1.0, 1.0).unwrap();
        assert_eq!(p.sample(f32::NAN), (0.0, 0.0, 0.0));
    }
}
