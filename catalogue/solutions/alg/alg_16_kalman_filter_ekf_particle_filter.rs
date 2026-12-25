//! ALG-16: 1D Kalman Filter (Predict & Update) — Reference Solution.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kalman1D {
    pub mean: f64,
    pub variance: f64,
}

impl Kalman1D {
    pub fn new(mean: f64, variance: f64) -> Self {
        assert!(variance >= 0.0, "variance must be non-negative");
        Self { mean, variance }
    }

    pub fn predict(&mut self, control_delta: f64, process_var: f64) {
        assert!(process_var >= 0.0, "process variance must be non-negative");
        self.mean += control_delta;
        self.variance += process_var;
    }

    pub fn update(&mut self, measurement: f64, measurement_var: f64) -> f64 {
        assert!(
            measurement_var >= 0.0,
            "measurement variance must be non-negative"
        );
        let denom = self.variance + measurement_var;
        let gain = if denom == 0.0 {
            0.0
        } else {
            self.variance / denom
        };
        self.mean += gain * (measurement - self.mean);
        self.variance *= 1.0 - gain;
        gain
    }
}
