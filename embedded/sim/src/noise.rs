//! Deterministic pseudo-random noise models for simulation:
//! `Lcg` RNG, Gaussian noise, noisy encoder quantization/slip, and an IMU
//! bias + white-noise + bias-random-walk model.

use crate::math;

/// Small deterministic 64-bit LCG (no_std-friendly; not cryptographic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lcg {
    state: u64,
}

impl Lcg {
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.state >> 32) as u32
    }

    /// Uniform sample in `[0, 1)`.
    pub fn uniform01(&mut self) -> f32 {
        let top24 = self.next_u32() >> 8;
        top24 as f32 / (1u32 << 24) as f32
    }

    /// Uniform sample in `[lo, hi)` (returns `lo` if invalid range).
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        if !lo.is_finite() || !hi.is_finite() || hi <= lo {
            return if lo.is_finite() { lo } else { 0.0 };
        }
        lo + (hi - lo) * self.uniform01()
    }

    /// Approximately Gaussian sample via Box–Muller; `std <= 0` returns `mean`.
    pub fn gaussian(&mut self, mean: f32, std_dev: f32) -> f32 {
        if !std_dev.is_finite() || std_dev <= 0.0 || !mean.is_finite() {
            return mean;
        }
        // Avoid ln(0).
        let u1 = (self.next_u32() as f32 + 1.0) / (u32::MAX as f32 + 2.0);
        let u2 = self.uniform01();
        let r = math::sqrt(-2.0 * math::ln(u1));
        let z = r * math::cos(math::TAU * u2);
        mean + std_dev * z
    }
}

/// Noisy quadrature-encoder model: accumulates true wheel travel, quantizes to
/// ticks, and randomly drops tick deltas with probability `slip_probability`
/// (models missed edges/slip/sampling loss).
#[derive(Debug, Clone, Copy)]
pub struct NoisyEncoder {
    ticks_per_rev: f32,
    wheel_radius: f32,
    slip_probability: f32,
    accumulated_distance: f32,
    last_raw_ticks: i32,
    rng: Lcg,
}

impl NoisyEncoder {
    pub fn new(ticks_per_rev: f32, wheel_radius: f32, slip_probability: f32, seed: u64) -> Self {
        Self {
            ticks_per_rev: if ticks_per_rev.is_finite() && ticks_per_rev > 0.0 {
                ticks_per_rev
            } else {
                1.0
            },
            wheel_radius: if wheel_radius.is_finite() && wheel_radius > 0.0 {
                wheel_radius
            } else {
                1.0
            },
            slip_probability: if slip_probability.is_finite() {
                slip_probability.clamp(0.0, 1.0)
            } else {
                0.0
            },
            accumulated_distance: 0.0,
            last_raw_ticks: 0,
            rng: Lcg::new(seed),
        }
    }

    /// Feed true wheel travel delta (m); returns integer tick delta since last call.
    pub fn update(&mut self, true_distance_delta: f32) -> i32 {
        if !true_distance_delta.is_finite() {
            return 0;
        }
        self.accumulated_distance += true_distance_delta;
        let circumference = math::TAU * self.wheel_radius;
        if !circumference.is_finite() || circumference <= 0.0 {
            return 0;
        }
        let raw = self.accumulated_distance / circumference * self.ticks_per_rev;
        let ticks = if raw >= 0.0 {
            (raw + 0.5) as i32
        } else {
            (raw - 0.5) as i32
        };
        let delta = ticks - self.last_raw_ticks;
        self.last_raw_ticks = ticks;
        if delta != 0 && self.rng.uniform01() < self.slip_probability {
            0
        } else {
            delta
        }
    }

    pub fn reset(&mut self) {
        self.accumulated_distance = 0.0;
        self.last_raw_ticks = 0;
    }
}

/// IMU noise model with white noise and a gyro bias random walk.
#[derive(Debug, Clone, Copy)]
pub struct ImuNoiseModel {
    gyro_noise_std: f32,
    gyro_bias_random_walk_std: f32,
    accel_noise_std: f32,
    gyro_bias: f32,
    accel_bias: f32,
    rng: Lcg,
}

impl ImuNoiseModel {
    pub fn new(
        seed: u64,
        gyro_noise_std: f32,
        gyro_bias_random_walk_std: f32,
        accel_noise_std: f32,
    ) -> Self {
        Self {
            gyro_noise_std: if gyro_noise_std.is_finite() {
                gyro_noise_std.max(0.0)
            } else {
                0.0
            },
            gyro_bias_random_walk_std: if gyro_bias_random_walk_std.is_finite() {
                gyro_bias_random_walk_std.max(0.0)
            } else {
                0.0
            },
            accel_noise_std: if accel_noise_std.is_finite() {
                accel_noise_std.max(0.0)
            } else {
                0.0
            },
            gyro_bias: 0.0,
            accel_bias: 0.0,
            rng: Lcg::new(seed),
        }
    }

    /// Sample a gyro rate (rad/s) from true rate and timestep `dt`.
    pub fn sample_gyro(&mut self, true_rate: f32, dt: f32) -> f32 {
        if !true_rate.is_finite() {
            return 0.0;
        }
        if dt.is_finite() && dt > 0.0 && self.gyro_bias_random_walk_std > 0.0 {
            self.gyro_bias += self
                .rng
                .gaussian(0.0, self.gyro_bias_random_walk_std * math::sqrt(dt));
        }
        true_rate + self.gyro_bias + self.rng.gaussian(0.0, self.gyro_noise_std)
    }

    pub fn sample_accel(&mut self, true_accel: f32) -> f32 {
        if !true_accel.is_finite() {
            return 0.0;
        }
        true_accel + self.accel_bias + self.rng.gaussian(0.0, self.accel_noise_std)
    }

    pub fn gyro_bias(&self) -> f32 {
        self.gyro_bias
    }

    pub fn accel_bias(&self) -> f32 {
        self.accel_bias
    }

    pub fn set_biases(&mut self, gyro_bias: f32, accel_bias: f32) {
        if gyro_bias.is_finite() {
            self.gyro_bias = gyro_bias;
        }
        if accel_bias.is_finite() {
            self.accel_bias = accel_bias;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_and_in_range() {
        let mut a = Lcg::new(42);
        let mut b = Lcg::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
        let mut rng = Lcg::new(7);
        for _ in 0..1000 {
            let u = rng.uniform01();
            assert!((0.0..1.0).contains(&u));
            let r = rng.range(-2.0, 3.0);
            assert!((-2.0..3.0).contains(&r));
        }
        assert_eq!(rng.range(5.0, 1.0), 5.0);
        assert_eq!(rng.range(f32::NAN, 1.0), 0.0);
    }

    #[test]
    fn gaussian_has_expected_mean_and_spread() {
        let mut rng = Lcg::new(12345);
        let n = 20_000;
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        for _ in 0..n {
            let x = rng.gaussian(1.5, 0.7) as f64;
            sum += x;
            sum_sq += x * x;
        }
        let mean = sum / n as f64;
        let var = sum_sq / n as f64 - mean * mean;
        assert!((mean - 1.5).abs() < 0.03, "mean={mean}");
        assert!((var.sqrt() - 0.7).abs() < 0.03, "std={}", var.sqrt());
        assert_eq!(rng.gaussian(2.0, 0.0), 2.0);
        assert_eq!(rng.gaussian(2.0, -1.0), 2.0);
    }

    #[test]
    fn encoder_quantization_without_slip() {
        let mut enc = NoisyEncoder::new(2048.0, 0.05, 0.0, 1);
        let circumference = core::f32::consts::TAU * 0.05;
        let mut total = 0;
        for _ in 0..10 {
            total += enc.update(circumference);
        }
        assert_eq!(total, 20_480);
        // Fractional moves accumulate until a full tick is crossed.
        let mut enc = NoisyEncoder::new(100.0, 1.0, 0.0, 1);
        let mut total = 0;
        for _ in 0..100 {
            total += enc.update(0.01 * core::f32::consts::TAU);
        }
        assert!((total - 100).abs() <= 1, "total={total}");
        enc.reset();
        assert_eq!(enc.update(0.0), 0);
    }

    #[test]
    fn encoder_slip_can_drop_ticks() {
        let mut enc = NoisyEncoder::new(100.0, 0.1, 1.0, 9);
        let circum = core::f32::consts::TAU * 0.1;
        // With slip probability 1, every tick delta is dropped.
        assert_eq!(enc.update(circum), 0);
        // Negative / NaN distances are safe.
        assert_eq!(enc.update(f32::NAN), 0);
        let mut enc2 = NoisyEncoder::new(100.0, 0.1, 0.5, 3);
        let mut received = 0;
        for _ in 0..100 {
            received += enc2.update(circum);
        }
        assert!(received > 3000 && received < 7000, "received={received}");
    }

    #[test]
    fn imu_noise_statistics_and_bias_random_walk() {
        let mut imu = ImuNoiseModel::new(99, 0.02, 0.01, 0.05);
        imu.set_biases(0.01, -0.02);
        let n = 10_000;
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        for _ in 0..n {
            let g = imu.sample_gyro(1.0, 0.001) as f64;
            sum += g;
            sum_sq += g * g;
        }
        let mean = sum / n as f64;
        let std = (sum_sq / n as f64 - mean * mean).sqrt();
        assert!((mean - (1.0 + 0.01)).abs() < 0.01, "mean={mean}");
        assert!((std - 0.02).abs() < 0.006, "std={std}");
        assert!(imu.gyro_bias().abs() > 1e-5);
        let a = imu.sample_accel(9.81);
        assert!((a - (9.81 - 0.02)).abs() < 0.5);
        assert_eq!(imu.sample_gyro(f32::NAN, 0.001), 0.0);
    }
}
