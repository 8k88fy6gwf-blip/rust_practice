//! 2D Monte Carlo localization / particle filter with range measurements to
//! known landmarks and systematic resampling.

use crate::kinematics::{wrap_to_pi, Pose2D};
use crate::math;
use crate::noise::Lcg;

/// Known landmark position (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landmark {
    pub x: f32,
    pub y: f32,
}

/// One hypothesis `(x, y, theta)` with normalized weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub theta: f32,
    pub weight: f32,
}

/// 2D particle filter.
#[derive(Debug, Clone)]
pub struct ParticleFilter2D {
    particles: Vec<Particle>,
    rng: Lcg,
}

impl ParticleFilter2D {
    /// Create `count` particles at the origin with uniform weights.
    pub fn new(count: usize, seed: u64) -> Self {
        let n = count.max(1);
        let w = 1.0 / n as f32;
        let particles = vec![
            Particle {
                x: 0.0,
                y: 0.0,
                theta: 0.0,
                weight: w
            };
            n
        ];
        Self {
            particles,
            rng: Lcg::new(seed),
        }
    }

    /// Reinitialize particles around `pose` with Gaussian position/heading spread.
    pub fn initialize_pose(&mut self, pose: Pose2D, pos_std: f32, theta_std: f32) {
        let n = self.particles.len().max(1);
        let w = 1.0 / n as f32;
        for p in &mut self.particles {
            p.x = pose.x + self.rng.gaussian(0.0, pos_std);
            p.y = pose.y + self.rng.gaussian(0.0, pos_std);
            p.theta = wrap_to_pi(pose.theta + self.rng.gaussian(0.0, theta_std));
            p.weight = w;
        }
    }

    /// Reinitialize particles uniformly across rectangular bounds (global localization).
    pub fn initialize_uniform(
        &mut self,
        x_range: (f32, f32),
        y_range: (f32, f32),
        theta_range: (f32, f32),
    ) {
        let n = self.particles.len().max(1);
        let w = 1.0 / n as f32;
        for p in &mut self.particles {
            p.x = self.rng.range(x_range.0, x_range.1);
            p.y = self.rng.range(y_range.0, y_range.1);
            p.theta = self.rng.range(theta_range.0, theta_range.1);
            p.weight = w;
        }
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    /// Motion update with Gaussian noise on linear/angular velocity.
    pub fn predict(
        &mut self,
        v: f32,
        omega: f32,
        dt: f32,
        linear_noise_std: f32,
        angular_noise_std: f32,
    ) {
        if !v.is_finite() || !omega.is_finite() || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        for p in &mut self.particles {
            let vn = v + self.rng.gaussian(0.0, linear_noise_std);
            let wn = omega + self.rng.gaussian(0.0, angular_noise_std);
            let (s, c) = math::sin_cos(p.theta);
            p.x += vn * c * dt;
            p.y += vn * s * dt;
            p.theta = wrap_to_pi(p.theta + wn * dt);
        }
    }

    /// Measurement update with ranges to landmarks (same order/length).
    /// Missing/non-finite ranges are ignored for that landmark.
    pub fn update_ranges(&mut self, ranges: &[f32], landmarks: &[Landmark], range_std: f32) {
        if !range_std.is_finite() || range_std <= 0.0 {
            return;
        }
        let inv_var = 1.0 / (range_std * range_std);
        let mut total = 0.0f32;
        for p in &mut self.particles {
            let mut log_like = 0.0f32;
            for (range, lm) in ranges.iter().zip(landmarks.iter()) {
                if !range.is_finite() {
                    continue;
                }
                let dx = lm.x - p.x;
                let dy = lm.y - p.y;
                let predicted = math::sqrt(dx * dx + dy * dy);
                let residual = range - predicted;
                log_like -= 0.5 * residual * residual * inv_var;
            }
            // Subtract a floor guard by shifting exponent via exp(log_like) (may underflow
            // to 0 with many landmarks; normalization below falls back to uniform).
            p.weight *= math::exp(log_like);
            if !p.weight.is_finite() || p.weight < 0.0 {
                p.weight = 0.0;
            }
            total += p.weight;
        }
        if total > 0.0 && total.is_finite() {
            for p in &mut self.particles {
                p.weight /= total;
            }
        } else {
            let w = 1.0 / self.particles.len() as f32;
            for p in &mut self.particles {
                p.weight = w;
            }
        }
    }

    /// Effective sample size `1 / sum(w_i^2)` (in `[1, N]`).
    pub fn effective_sample_size(&self) -> f32 {
        let sum_sq: f32 = self.particles.iter().map(|p| p.weight * p.weight).sum();
        if sum_sq > 0.0 && sum_sq.is_finite() {
            1.0 / sum_sq
        } else {
            self.particles.len() as f32
        }
    }

    /// Systematic resampling: clones particles proportional to weight and resets weights.
    pub fn resample_systematic(&mut self) {
        let n = self.particles.len();
        if n == 0 {
            return;
        }
        let step = 1.0 / n as f32;
        let start = self.rng.uniform01() * step;
        let old = self.particles.clone();
        let mut new_particles = Vec::with_capacity(n);
        let mut cdf = old[0].weight;
        let mut idx = 0usize;
        for i in 0..n {
            let target = start + i as f32 * step;
            while target > cdf && idx + 1 < n {
                idx += 1;
                cdf += old[idx].weight;
            }
            let mut p = old[idx];
            p.weight = step;
            new_particles.push(p);
        }
        self.particles = new_particles;
    }

    /// Weighted mean pose; heading uses circular mean (`atan2(sum w sin, sum w cos)`).
    pub fn estimate_pose(&self) -> Pose2D {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut sin_sum = 0.0;
        let mut cos_sum = 0.0;
        let mut wsum = 0.0;
        for p in &self.particles {
            x += p.weight * p.x;
            y += p.weight * p.y;
            let (s, c) = math::sin_cos(p.theta);
            sin_sum += p.weight * s;
            cos_sum += p.weight * c;
            wsum += p.weight;
        }
        if wsum > 0.0 && wsum.is_finite() {
            Pose2D {
                x: x / wsum,
                y: y / wsum,
                theta: math::atan2(sin_sum, cos_sum),
            }
        } else {
            Pose2D::default()
        }
    }

    /// Weighted position standard deviation (trace of covariance over x, y).
    pub fn position_spread(&self) -> f32 {
        let mean = self.estimate_pose();
        let mut var = 0.0;
        let mut wsum = 0.0;
        for p in &self.particles {
            let dx = p.x - mean.x;
            let dy = p.y - mean.y;
            var += p.weight * (dx * dx + dy * dy);
            wsum += p.weight;
        }
        if wsum > 0.0 {
            math::sqrt(var / wsum)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn landmarks() -> Vec<Landmark> {
        vec![
            Landmark { x: 0.0, y: 0.0 },
            Landmark { x: 5.0, y: 0.0 },
            Landmark { x: 2.0, y: 5.0 },
        ]
    }

    fn true_ranges(pose: Pose2D, lms: &[Landmark]) -> Vec<f32> {
        lms.iter()
            .map(|lm| {
                let dx = lm.x - pose.x;
                let dy = lm.y - pose.y;
                (dx * dx + dy * dy).sqrt()
            })
            .collect()
    }

    #[test]
    fn initialization_weights_and_estimate() {
        let mut pf = ParticleFilter2D::new(200, 1);
        let sum: f32 = pf.particles().iter().map(|p| p.weight).sum();
        assert!((sum - 1.0).abs() < 1e-4);
        pf.initialize_pose(Pose2D::new(2.0, -1.0, 0.5), 0.5, 0.2);
        let est = pf.estimate_pose();
        assert!((est.x - 2.0).abs() < 0.2);
        assert!((est.y + 1.0).abs() < 0.2);
        assert!(wrap_to_pi(est.theta - 0.5).abs() < 0.1);
        let sum: f32 = pf.particles().iter().map(|p| p.weight).sum();
        assert!((sum - 1.0).abs() < 1e-4);
    }

    #[test]
    fn zero_noise_prediction_matches_motion() {
        let mut pf = ParticleFilter2D::new(10, 2);
        pf.initialize_pose(Pose2D::default(), 0.0, 0.0);
        pf.predict(1.0, 0.5, 1.0, 0.0, 0.0);
        let est = pf.estimate_pose();
        assert!((est.x - 1.0).abs() < 1e-4);
        assert!(est.y.abs() < 1e-4);
        assert!((est.theta - 0.5).abs() < 1e-4);
    }

    #[test]
    fn update_concentrates_weights_and_resample_normalizes() {
        let mut pf = ParticleFilter2D::new(300, 7);
        pf.initialize_uniform(
            (-2.0, 4.0),
            (-2.0, 4.0),
            (-core::f32::consts::PI, core::f32::consts::PI),
        );
        let lms = landmarks();
        let truth = Pose2D::new(1.5, 0.8, 0.4);
        let ranges = true_ranges(truth, &lms);
        let ess_before = pf.effective_sample_size();
        pf.update_ranges(&ranges, &lms, 0.2);
        let ess_after = pf.effective_sample_size();
        assert!(ess_after < ess_before, "ess {ess_before} -> {ess_after}");
        let wsum: f32 = pf.particles().iter().map(|p| p.weight).sum();
        assert!((wsum - 1.0).abs() < 1e-4);
        pf.resample_systematic();
        let ess_resampled = pf.effective_sample_size();
        assert!((ess_resampled - 300.0).abs() < 1.0);
    }

    #[test]
    fn localizes_uniformly_initialized_robot() {
        let mut pf = ParticleFilter2D::new(1500, 42);
        pf.initialize_uniform(
            (-2.0, 4.0),
            (-2.0, 4.0),
            (-core::f32::consts::PI, core::f32::consts::PI),
        );
        let lms = landmarks();
        let truth = Pose2D::new(1.5, 0.8, 0.4);
        let ranges = true_ranges(truth, &lms);
        for _ in 0..8 {
            pf.update_ranges(&ranges, &lms, 0.15);
            pf.resample_systematic();
        }
        let est = pf.estimate_pose();
        let ex = est.x - truth.x;
        let ey = est.y - truth.y;
        assert!(
            (ex * ex + ey * ey).sqrt() < 0.25,
            "est={est:?} truth={truth:?}"
        );
        assert!(pf.position_spread() < 0.35);
    }

    #[test]
    fn invalid_inputs_and_weight_underflow_are_safe() {
        let mut pf = ParticleFilter2D::new(50, 3);
        pf.predict(f32::NAN, 0.0, 1.0, 0.1, 0.1);
        pf.predict(1.0, 0.0, 0.0, 0.1, 0.1);
        pf.update_ranges(&[1.0], &[Landmark { x: 0.0, y: 0.0 }], 0.0);
        // Huge range residual underflows all weights; fallback to uniform.
        pf.update_ranges(&[1e9, 1e9, 1e9], &landmarks(), 1e-3);
        let wsum: f32 = pf.particles().iter().map(|p| p.weight).sum();
        assert!((wsum - 1.0).abs() < 1e-3);
        let est = pf.estimate_pose();
        assert!(est.x.is_finite() && est.y.is_finite() && est.theta.is_finite());
    }
}
