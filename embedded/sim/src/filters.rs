//! Signal filters used in sensor processing and state estimation.

use crate::kinematics::wrap_to_pi;

/// First-order exponential low-pass filter:
/// `y[k] = y[k-1] + alpha * (x[k] - y[k-1])`.
#[derive(Debug, Clone, Copy)]
pub struct LowPass {
    alpha: f32,
    state: f32,
    initialized: bool,
}

impl LowPass {
    /// `alpha` in `[0, 1]`: 1 = no smoothing, smaller = heavier smoothing.
    pub fn new(alpha: f32) -> Self {
        Self {
            alpha: if alpha.is_finite() {
                alpha.clamp(0.0, 1.0)
            } else {
                1.0
            },
            state: 0.0,
            initialized: false,
        }
    }

    /// Create a filter from a time constant `tau` (seconds) and sample period `dt`.
    /// Uses `alpha = dt / (tau + dt)`.
    pub fn from_time_constant(tau: f32, dt: f32) -> Self {
        let alpha = if tau > 0.0 && dt > 0.0 && tau.is_finite() && dt.is_finite() {
            dt / (tau + dt)
        } else {
            1.0
        };
        Self::new(alpha)
    }

    pub fn update(&mut self, x: f32) -> f32 {
        if !x.is_finite() {
            return self.state;
        }
        if !self.initialized {
            self.state = x;
            self.initialized = true;
        } else {
            self.state += self.alpha * (x - self.state);
        }
        self.state
    }

    pub fn reset(&mut self) {
        self.state = 0.0;
        self.initialized = false;
    }

    pub fn value(&self) -> f32 {
        self.state
    }
}

/// Fixed-capacity moving average using no heap allocation (ring buffer).
/// `N` must be > 0 to produce meaningful averages (N = 0 returns 0).
#[derive(Debug, Clone, Copy)]
pub struct MovingAverage<const N: usize> {
    buf: [f32; N],
    idx: usize,
    count: usize,
    sum: f32,
}

impl<const N: usize> MovingAverage<N> {
    pub fn new() -> Self {
        Self {
            buf: [0.0; N],
            idx: 0,
            count: 0,
            sum: 0.0,
        }
    }

    /// Push a sample and return the current average over the last `min(N, count)` samples.
    pub fn push(&mut self, x: f32) -> f32 {
        if N == 0 || !x.is_finite() {
            return self.average();
        }
        if self.count < N {
            self.count += 1;
        } else {
            self.sum -= self.buf[self.idx];
        }
        // Recompute occasionally? Floating error is tolerable for control/filtering;
        // clamp tiny drift by rebuilding only if needed (kept simple for no_std).
        self.buf[self.idx] = x;
        self.sum += x;
        self.idx = (self.idx + 1) % N;
        self.average()
    }

    pub fn average(&self) -> f32 {
        if self.count == 0 {
            0.0
        } else {
            self.sum / self.count as f32
        }
    }

    pub fn is_full(&self) -> bool {
        self.count == N && N > 0
    }

    pub fn clear(&mut self) {
        self.buf = [0.0; N];
        self.idx = 0;
        self.count = 0;
        self.sum = 0.0;
    }
}

impl<const N: usize> Default for MovingAverage<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Complementary filter for a single angle (e.g., tilt from gyro rate + accel angle).
///
/// Gyro rate is integrated for short-term response and blended with the absolute
/// accelerometer angle with time constant `tau` (seconds).
#[derive(Debug, Clone, Copy)]
pub struct ComplementaryFilter {
    tau: f32,
    angle: f32,
    initialized: bool,
}

impl ComplementaryFilter {
    pub fn new(tau: f32) -> Self {
        Self {
            tau: if tau > 0.0 && tau.is_finite() {
                tau
            } else {
                1.0
            },
            angle: 0.0,
            initialized: false,
        }
    }

    /// Seed or reset the estimate to a known angle (radians).
    pub fn reset(&mut self, accel_angle: f32) {
        self.angle = if accel_angle.is_finite() {
            accel_angle
        } else {
            0.0
        };
        self.initialized = true;
    }

    pub fn angle(&self) -> f32 {
        self.angle
    }

    /// Update with gyro angular rate (rad/s), accelerometer-derived angle (rad),
    /// and sample period `dt` (seconds).
    pub fn update(&mut self, gyro_rate: f32, accel_angle: f32, dt: f32) -> f32 {
        if !dt.is_finite() || dt <= 0.0 || !gyro_rate.is_finite() || !accel_angle.is_finite() {
            return self.angle;
        }
        if !self.initialized {
            self.angle = accel_angle;
            self.initialized = true;
            return self.angle;
        }
        let predicted = self.angle + gyro_rate * dt;
        let alpha = self.tau / (self.tau + dt);
        self.angle = wrap_to_pi(predicted + (1.0 - alpha) * wrap_to_pi(accel_angle - predicted));
        self.angle
    }
}

/// Scalar Kalman filter for a single state (e.g., slowly varying position/offset) with
/// a random-walk process model: `x' = x + w`, `z = x + v`.
#[derive(Debug, Clone, Copy)]
pub struct KalmanFilter1D {
    x: f32,
    p: f32,
    q: f32,
    r: f32,
}

impl KalmanFilter1D {
    pub fn new(
        initial_x: f32,
        initial_p: f32,
        process_noise_q: f32,
        measurement_noise_r: f32,
    ) -> Self {
        Self {
            x: if initial_x.is_finite() {
                initial_x
            } else {
                0.0
            },
            p: if initial_p.is_finite() {
                initial_p.max(0.0)
            } else {
                0.0
            },
            q: if process_noise_q.is_finite() {
                process_noise_q.max(0.0)
            } else {
                0.0
            },
            r: if measurement_noise_r.is_finite() {
                measurement_noise_r.max(0.0)
            } else {
                1.0
            },
        }
    }

    pub fn state(&self) -> f32 {
        self.x
    }

    pub fn covariance(&self) -> f32 {
        self.p
    }

    /// Predict step for random-walk state with `dt` seconds (`P += Q * dt`).
    pub fn predict(&mut self, dt: f32) {
        if dt > 0.0 && dt.is_finite() {
            self.p += self.q * dt;
        }
    }

    /// Measurement update; returns the posterior state estimate.
    pub fn update(&mut self, measurement: f32) -> f32 {
        if !measurement.is_finite() {
            return self.x;
        }
        let s = self.p + self.r;
        if s <= 0.0 || !s.is_finite() {
            self.x = measurement;
            self.p = 0.0;
            return self.x;
        }
        let k = self.p / s;
        self.x += k * (measurement - self.x);
        self.p *= 1.0 - k;
        if self.p < 0.0 {
            self.p = 0.0;
        }
        self.x
    }

    /// Convenience predict+update with `dt`.
    pub fn step(&mut self, measurement: f32, dt: f32) -> f32 {
        self.predict(dt);
        self.update(measurement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_pass_first_sample_initializes_and_smooths() {
        let mut lp = LowPass::new(0.25);
        assert_eq!(lp.update(10.0), 10.0);
        assert_eq!(lp.update(20.0), 12.5);
        assert_eq!(lp.update(20.0), 14.375);
        lp.reset();
        assert_eq!(lp.update(4.0), 4.0);
        // NaN ignored.
        assert_eq!(lp.update(f32::NAN), 4.0);
    }

    #[test]
    fn low_pass_from_time_constant() {
        let mut lp = LowPass::from_time_constant(1.0, 0.1);
        // alpha = 0.1/1.1 ≈ 0.0909
        assert_eq!(lp.update(0.0), 0.0);
        let y = lp.update(1.0);
        assert!((y - 0.1 / 1.1).abs() < 1e-5);
        let mut lp_bad = LowPass::from_time_constant(0.0, 0.1);
        assert_eq!(lp_bad.update(5.0), 5.0);
    }

    #[test]
    fn moving_average_fixed_window() {
        let mut avg: MovingAverage<4> = MovingAverage::new();
        assert_eq!(avg.average(), 0.0);
        assert_eq!(avg.push(2.0), 2.0);
        assert_eq!(avg.push(4.0), 3.0);
        assert_eq!(avg.push(6.0), 4.0);
        assert_eq!(avg.push(8.0), 5.0);
        assert!(avg.is_full());
        // Window slides: drops 2.0, adds 10.0 => (4+6+8+10)/4 = 7.
        assert_eq!(avg.push(10.0), 7.0);
        avg.clear();
        assert_eq!(avg.average(), 0.0);
        assert!(!avg.is_full());
    }

    #[test]
    fn moving_average_zero_length_is_safe() {
        let mut avg: MovingAverage<0> = MovingAverage::new();
        assert_eq!(avg.push(1.0), 0.0);
        assert_eq!(avg.average(), 0.0);
    }

    #[test]
    fn complementary_filter_tracks_static_angle_and_rejects_noise() {
        let mut cf = ComplementaryFilter::new(1.0);
        assert_eq!(cf.update(0.0, 0.5, 0.01), 0.5);
        // Gyro reads 0 (true true), accel noisy alternating ±0.2 around 0.5.
        let mut out = 0.5;
        for i in 0..2000 {
            let noisy = if i % 2 == 0 { 0.7 } else { 0.3 };
            out = cf.update(0.0, noisy, 0.01);
        }
        assert!((out - 0.5).abs() < 0.03, "out = {out}");
    }

    #[test]
    fn complementary_filter_trusts_gyro_short_term() {
        let mut cf = ComplementaryFilter::new(2.0);
        cf.reset(0.0);
        // True rotation at 1 rad/s while accel erroneously says 0 for a short time.
        let dt = 0.01;
        let mut out = 0.0;
        for _ in 0..50 {
            out = cf.update(1.0, 0.0, dt);
        }
        // 0.5 s of gyro integration, weakened slightly by accel correction.
        assert!(out > 0.3 && out < 0.5, "out = {out}");
    }

    #[test]
    fn complementary_filter_wraps_near_pi() {
        let mut cf = ComplementaryFilter::new(0.5);
        cf.reset(std::f32::consts::PI - 0.05);
        // Gyro pushes past pi -> should wrap to near -pi.
        let out = cf.update(1.0, std::f32::consts::PI - 0.05, 0.1);
        assert!(out < 0.0 && out > -std::f32::consts::PI, "out = {out}");
    }

    #[test]
    fn kalman_converges_to_constant_with_noise() {
        let mut kf = KalmanFilter1D::new(0.0, 1.0, 0.01, 1.0);
        let mut out = 0.0;
        for i in 0..500 {
            let z = if i % 2 == 0 { 5.2 } else { 4.8 };
            out = kf.step(z, 0.01);
        }
        assert!((out - 5.0).abs() < 0.1, "out = {out}");
        assert!(kf.covariance() < 0.05, "p = {}", kf.covariance());
    }

    #[test]
    fn kalman_covariance_drops_without_process_noise() {
        let mut kf = KalmanFilter1D::new(0.0, 1.0, 0.0, 1.0);
        let p0 = kf.covariance();
        let _ = kf.update(1.0);
        let p1 = kf.covariance();
        assert!(p1 < p0);
        kf.predict(0.01);
        assert_eq!(kf.covariance(), p1);
    }

    #[test]
    fn kalman_ignores_nan_and_handles_zero_uncertainty() {
        let mut kf = KalmanFilter1D::new(3.0, 1.0, 0.0, 1.0);
        assert_eq!(kf.update(f32::NAN), 3.0);
        let mut exact = KalmanFilter1D::new(0.0, 0.0, 0.0, 0.0);
        assert_eq!(exact.update(2.0), 2.0);
        assert_eq!(exact.covariance(), 0.0);
    }
}
