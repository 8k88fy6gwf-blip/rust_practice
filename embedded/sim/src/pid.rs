//! Discrete PID controller suitable for motor velocity/position loops.
//!
//! Features:
//! - derivative on measurement (no derivative kick on setpoint changes),
//! - first-order low-pass filter on the derivative term,
//! - output clamping, integral clamping, conditional-integration anti-windup,
//! - explicit `dt` (seconds) so variable/measured loop periods work.

/// PID configuration. All gains/outputs are in the caller's chosen units:
/// error units * `kp` = output units; `ki` = output units / (error * second);
/// `kd` = output units * second / error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PidConfig {
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
    pub output_min: f32,
    pub output_max: f32,
    pub integral_min: f32,
    pub integral_max: f32,
    /// Time constant (seconds) for the derivative low-pass filter. 0 disables filtering.
    pub derivative_filter_tau: f32,
}

impl PidConfig {
    /// Convenience constructor for a symmetric output/integral-clamped PID.
    pub fn symmetric(kp: f32, ki: f32, kd: f32, output_limit: f32, integral_limit: f32) -> Self {
        Self {
            kp,
            ki,
            kd,
            output_min: -output_limit,
            output_max: output_limit,
            integral_min: -integral_limit,
            integral_max: integral_limit,
            derivative_filter_tau: 0.0,
        }
    }

    pub fn with_derivative_filter(mut self, tau: f32) -> Self {
        self.derivative_filter_tau = tau.max(0.0);
        self
    }
}

/// Discrete PID state.
#[derive(Debug, Clone, Copy)]
pub struct Pid {
    cfg: PidConfig,
    integral: f32,
    prev_measurement: f32,
    derivative_filtered: f32,
    initialized: bool,
}

impl Pid {
    pub const fn new(cfg: PidConfig) -> Self {
        Self {
            cfg,
            integral: 0.0,
            prev_measurement: 0.0,
            derivative_filtered: 0.0,
            initialized: false,
        }
    }

    /// Clear integral and derivative history (use on mode switches/enable).
    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.prev_measurement = 0.0;
        self.derivative_filtered = 0.0;
        self.initialized = false;
    }

    /// Current integral state (integral of error, not multiplied by `ki`).
    pub fn integral(&self) -> f32 {
        self.integral
    }

    /// Current filtered derivative-of-measurement contribution.
    pub fn filtered_derivative(&self) -> f32 {
        self.derivative_filtered
    }

    pub fn config(&self) -> &PidConfig {
        &self.cfg
    }

    /// Update the controller.
    ///
    /// `dt` is in seconds. Invalid (`<= 0`, NaN, infinite) `dt` returns 0.0 and
    /// leaves the controller state unchanged.
    pub fn update(&mut self, setpoint: f32, measurement: f32, dt: f32) -> f32 {
        if !dt.is_finite() || dt <= 0.0 {
            return 0.0;
        }
        if !setpoint.is_finite() || !measurement.is_finite() {
            return 0.0;
        }
        let lower = self.cfg.output_min.min(self.cfg.output_max);
        let upper = self.cfg.output_min.max(self.cfg.output_max);
        let ilower = self.cfg.integral_min.min(self.cfg.integral_max);
        let iupper = self.cfg.integral_min.max(self.cfg.integral_max);

        let error = setpoint - measurement;
        let p = self.cfg.kp * error;

        let mut d_raw = 0.0;
        if self.initialized {
            d_raw = -(measurement - self.prev_measurement) / dt;
        }
        let alpha = if self.cfg.derivative_filter_tau > 0.0 {
            dt / (self.cfg.derivative_filter_tau + dt)
        } else {
            1.0
        };
        self.derivative_filtered += alpha * (d_raw - self.derivative_filtered);
        self.prev_measurement = measurement;
        self.initialized = true;
        let d = self.cfg.kd * self.derivative_filtered;

        // Conditional integration: don't integrate further into saturation.
        if self.cfg.ki != 0.0 {
            let candidate_integral = (self.integral + error * dt).clamp(ilower, iupper);
            let candidate_output = p + d + self.cfg.ki * candidate_integral;
            let saturated_high = candidate_output > upper && error > 0.0;
            let saturated_low = candidate_output < lower && error < 0.0;
            if !(saturated_high || saturated_low) {
                self.integral = candidate_integral;
            }
        }

        let output = p + d + self.cfg.ki * self.integral;
        output.clamp(lower, upper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(kp: f32, ki: f32, kd: f32, limit: f32) -> PidConfig {
        PidConfig::symmetric(kp, ki, kd, limit, 10.0)
    }

    #[test]
    fn proportional_response() {
        let mut pid = Pid::new(cfg(2.0, 0.0, 0.0, 100.0));
        let out = pid.update(3.0, 1.0, 0.01);
        assert!((out - 4.0).abs() < 1e-6);
        assert_eq!(pid.integral(), 0.0);
    }

    #[test]
    fn output_is_clamped() {
        let mut pid = Pid::new(cfg(100.0, 0.0, 0.0, 1.0));
        let out = pid.update(10.0, 0.0, 0.01);
        assert_eq!(out, 1.0);
        let out = pid.update(-10.0, 0.0, 0.01);
        assert_eq!(out, -1.0);
    }

    #[test]
    fn integral_removes_steady_state_error_on_first_order_plant() {
        // Plant: dv/dt = (-v + u) / tau, tau = 0.5 s, target velocity 1.0.
        let mut pid = Pid::new(cfg(2.0, 8.0, 0.0, 10.0));
        let dt = 0.001f32;
        let mut v = 0.0f32;
        for _ in 0..4000 {
            let u = pid.update(1.0, v, dt);
            v += dt * (-v + u) / 0.5;
        }
        assert!((v - 1.0).abs() < 0.02, "v = {v}");
    }

    #[test]
    fn anti_windup_stops_integral_during_saturation() {
        let mut c = PidConfig::symmetric(1.0, 5.0, 0.0, 1.0, 1000.0);
        c.integral_min = -1000.0;
        c.integral_max = 1000.0;
        let mut pid = Pid::new(c);
        // Large positive error with output saturated high: integral must not grow.
        for _ in 0..1000 {
            let out = pid.update(100.0, 0.0, 0.01);
            assert_eq!(out, 1.0);
        }
        assert!(pid.integral().abs() < 1e-4, "integral = {}", pid.integral());

        // Negative error saturated low also doesn't wind up.
        for _ in 0..1000 {
            let out = pid.update(-100.0, 0.0, 0.01);
            assert_eq!(out, -1.0);
        }
        assert!(pid.integral().abs() < 1e-4, "integral = {}", pid.integral());
    }

    #[test]
    fn integral_clamped_to_bounds() {
        let mut c = cfg(0.0, 1.0, 0.0, 100.0);
        c.integral_min = -0.5;
        c.integral_max = 0.5;
        let mut pid = Pid::new(c);
        for _ in 0..1000 {
            let _ = pid.update(1.0, 0.0, 0.01);
        }
        assert!((pid.integral() - 0.5).abs() < 1e-5);
    }

    #[test]
    fn derivative_on_measurement_avoids_setpoint_kick() {
        let mut pid = Pid::new(cfg(0.0, 0.0, 1.0, 100.0));
        let _ = pid.update(0.0, 0.0, 0.01);
        // Step the setpoint; measurement unchanged => no derivative spike.
        let out = pid.update(5.0, 0.0, 0.01);
        assert!(out.abs() < 1e-6, "setpoint kick: {out}");
    }

    #[test]
    fn derivative_reacts_to_measurement_change() {
        let mut pid = Pid::new(cfg(0.0, 0.0, 1.0, 100.0));
        let _ = pid.update(0.0, 0.0, 0.01);
        // Measurement rises 0.1 in 0.01s => derivative is -10 => output -10.
        let out = pid.update(0.0, 0.1, 0.01);
        assert!((out - (-10.0)).abs() < 1e-4, "out = {out}");
    }

    #[test]
    fn derivative_filter_smooths_measurement_step() {
        let mut pid = Pid::new(cfg(0.0, 0.0, 1.0, 100.0).with_derivative_filter(0.05));
        let _ = pid.update(0.0, 0.0, 0.01);
        let first = pid.update(0.0, 0.1, 0.01);
        // alpha = 0.01/(0.05+0.01) = 1/6 => derivative -10 * 1/6.
        assert!((first - (-10.0 / 6.0)).abs() < 1e-3, "first = {first}");
        let second = pid.update(0.0, 0.1, 0.01);
        // Filtered derivative decays toward 0 when measurement stops moving.
        assert!(second.abs() < first.abs());
        for _ in 0..1000 {
            let _ = pid.update(0.0, 0.1, 0.01);
        }
        assert!(pid.filtered_derivative().abs() < 1e-3);
    }

    #[test]
    fn reset_clears_state() {
        let mut pid = Pid::new(cfg(1.0, 1.0, 0.1, 10.0));
        for _ in 0..100 {
            let _ = pid.update(5.0, 0.0, 0.01);
        }
        assert!(pid.integral() > 0.0);
        pid.reset();
        assert_eq!(pid.integral(), 0.0);
        assert_eq!(pid.filtered_derivative(), 0.0);
        // After reset, derivative should not spike from stale prev_measurement.
        let out = pid.update(0.0, 10.0, 0.01);
        assert!(out <= 10.0);
    }

    #[test]
    fn invalid_dt_returns_zero_and_preserves_state() {
        let mut pid = Pid::new(cfg(2.0, 0.0, 0.0, 10.0));
        assert_eq!(pid.update(1.0, 0.0, 0.0), 0.0);
        assert_eq!(pid.update(1.0, 0.0, -0.1), 0.0);
        assert_eq!(pid.update(1.0, 0.0, f32::NAN), 0.0);
        assert_eq!(pid.update(f32::NAN, 0.0, 0.01), 0.0);
        assert_eq!(pid.update(1.0, 0.0, 0.01), 2.0);
    }

    #[test]
    fn reversed_output_bounds_are_normalized() {
        let mut pid = Pid::new(PidConfig {
            kp: 10.0,
            ki: 0.0,
            kd: 0.0,
            output_min: 5.0,
            output_max: -5.0,
            integral_min: 1.0,
            integral_max: -1.0,
            derivative_filter_tau: 0.0,
        });
        let out = pid.update(-10.0, 0.0, 0.01);
        assert_eq!(out, -5.0);
    }
}
