//! Stage 3 — Backpropagation from scratch on XOR.
//!
//! A 2-2-1 network with `tanh` hidden units and a `sigmoid` output. The whole
//! training loop is: forward -> MSE loss -> chain rule backward -> SGD update.
//! This is the same loop as a billion-parameter LLM, just with scalar arithmetic
//! instead of matrix kernels.

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

#[derive(Debug, Clone)]
pub struct Mlp {
    /// `w1[j][i]` maps input `i` to hidden unit `j`.
    pub w1: [[f64; 2]; 2],
    pub b1: [f64; 2],
    /// `w2[j]` maps hidden unit `j` to the scalar output.
    pub w2: [f64; 2],
    pub b2: f64,
}

impl Mlp {
    pub fn new(seed: u64) -> Self {
        let mut rng = Lcg::new(seed);
        Self {
            w1: [
                [rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5)],
                [rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5)],
            ],
            b1: [0.0, 0.0],
            w2: [rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5)],
            b2: 0.0,
        }
    }

    /// Returns `(hidden activations, sigmoid output)`.
    pub fn forward(&self, x: [f64; 2]) -> ([f64; 2], f64) {
        let mut h = [0.0; 2];
        for j in 0..2 {
            let z = self.b1[j] + self.w1[j][0] * x[0] + self.w1[j][1] * x[1];
            h[j] = z.tanh();
        }
        let z = self.b2 + self.w2[0] * h[0] + self.w2[1] * h[1];
        let y = 1.0 / (1.0 + (-z).exp());
        (h, y)
    }

    pub fn predict(&self, x: [f64; 2]) -> f64 {
        self.forward(x).1
    }

    pub fn mse(&self, samples: &[([f64; 2], f64)]) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let total: f64 = samples
            .iter()
            .map(|(x, target)| {
                let err = self.predict(*x) - *target;
                err * err
            })
            .sum();
        total / samples.len() as f64
    }

    /// One SGD step on one sample using MSE loss; returns the sample loss.
    pub fn train_sample(&mut self, x: [f64; 2], target: f64, lr: f64) -> f64 {
        let (h, y) = self.forward(x);
        let loss = 0.5 * (y - target) * (y - target);

        // dL/dz_out for sigmoid + MSE.
        let dz = (y - target) * y * (1.0 - y);
        let old_w2 = self.w2;
        // Gradients for hidden pre-activations.
        let mut dh = [0.0; 2];
        for j in 0..2 {
            dh[j] = dz * old_w2[j] * (1.0 - h[j] * h[j]);
        }

        // SGD updates (input grads skipped: x is data, not a parameter).
        for j in 0..2 {
            self.w2[j] -= lr * dz * h[j];
            self.w1[j][0] -= lr * dh[j] * x[0];
            self.w1[j][1] -= lr * dh[j] * x[1];
            self.b1[j] -= lr * dh[j];
        }
        self.b2 -= lr * dz;
        loss
    }

    /// Train on XOR for `epochs` full passes, returning final MSE.
    pub fn train_xor(&mut self, epochs: usize, lr: f64) -> f64 {
        const XOR: [([f64; 2], f64); 4] = [
            ([0.0, 0.0], 0.0),
            ([0.0, 1.0], 1.0),
            ([1.0, 0.0], 1.0),
            ([1.0, 1.0], 0.0),
        ];
        for _ in 0..epochs {
            for (x, y) in XOR {
                self.train_sample(x, y, lr);
            }
        }
        self.mse(&XOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_produces_bounded_activations() {
        let net = Mlp::new(7);
        let (h, y) = net.forward([0.0, 1.0]);
        assert!((-1.0..=1.0).contains(&h[0]) && (-1.0..=1.0).contains(&h[1]));
        assert!(y > 0.0 && y < 1.0);
        assert_eq!(net.predict([0.0, 1.0]), y);
    }

    #[test]
    fn backprop_learns_xor() {
        // Seed 42 is a known-good deterministic initialization for this tiny net.
        let mut net = Mlp::new(42);
        let before = net.mse(&[
            ([0.0, 0.0], 0.0),
            ([0.0, 1.0], 1.0),
            ([1.0, 0.0], 1.0),
            ([1.0, 1.0], 0.0),
        ]);
        let after = net.train_xor(20_000, 0.5);
        assert!(after < 0.02, "XOR MSE did not converge: {after}");
        assert!(after < before);
        for (x, y) in [
            ([0.0, 0.0], 0.0),
            ([0.0, 1.0], 1.0),
            ([1.0, 0.0], 1.0),
            ([1.0, 1.0], 0.0),
        ] {
            let pred = net.predict(x);
            let pred_class = if pred >= 0.5 { 1.0 } else { 0.0 };
            assert_eq!(pred_class, y, "wrong XOR output for {x:?}: {pred}");
        }
    }

    #[test]
    fn training_decreases_loss_and_supports_fp_gradients() {
        let mut net = Mlp::new(42);
        let sample = ([0.3, 0.8], 1.0);
        let before = net.predict(sample.0);
        for _ in 0..50 {
            net.train_sample(sample.0, sample.1, 0.2);
        }
        let after = net.predict(sample.0);
        assert!(after > before);

        // Finite-difference check on one weight matches the analytic update direction.
        let eps = 1e-6;
        let base = Mlp::new(3);
        let (_, y0) = base.forward([0.6, 0.2]);
        let mut plus = base.clone();
        plus.w2[0] += eps;
        let mut minus = base.clone();
        minus.w2[0] -= eps;
        let numeric = (plus.forward([0.6, 0.2]).1 - minus.forward([0.6, 0.2]).1) / (2.0 * eps);
        let (h, y) = base.forward([0.6, 0.2]);
        let analytic = y * (1.0 - y) * h[0];
        assert!((numeric - analytic).abs() < 1e-6);
        assert!(y0 > 0.0 && y0 < 1.0);
    }
}
