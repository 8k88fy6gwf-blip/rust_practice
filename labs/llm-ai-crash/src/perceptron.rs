//! Stage 2 — The perceptron: the simplest trainable classifier.
//!
//! A perceptron computes `y_hat = step(w·x + b)` and updates `w += lr * (y - y_hat) * x`
//! on mistakes. It is guaranteed to converge on linearly separable data and can
//! never represent XOR — the classic motivation for hidden layers.

#[derive(Debug, Clone)]
pub struct Perceptron {
    pub weights: Vec<f64>,
    pub bias: f64,
    pub lr: f64,
}

impl Perceptron {
    pub fn new(inputs: usize, lr: f64) -> Self {
        Self {
            weights: vec![0.0; inputs],
            bias: 0.0,
            lr,
        }
    }

    /// Step activation: `>= 0` is class 1, otherwise class 0.
    pub fn predict(&self, x: &[f64]) -> i32 {
        let mut z = self.bias;
        for (w, xi) in self.weights.iter().zip(x) {
            z += w * xi;
        }
        if z >= 0.0 { 1 } else { 0 }
    }

    /// One pass over the samples; returns the number of mistakes.
    pub fn train_epoch(&mut self, samples: &[([f64; 2], i32)]) -> usize {
        let mut mistakes = 0;
        for (x, y) in samples {
            let pred = self.predict(&x[..]);
            let err = y - pred;
            if err != 0 {
                mistakes += 1;
                for i in 0..self.weights.len() {
                    self.weights[i] += self.lr * err as f64 * x[i];
                }
                self.bias += self.lr * err as f64;
            }
        }
        mistakes
    }

    /// Train until a clean epoch or `epochs` budget; returns mistakes in the last epoch.
    pub fn fit(&mut self, samples: &[([f64; 2], i32)], epochs: usize) -> usize {
        let mut last = samples.len();
        for _ in 0..epochs {
            last = self.train_epoch(samples);
            if last == 0 {
                break;
            }
        }
        last
    }

    pub fn accuracy(&self, samples: &[([f64; 2], i32)]) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let hits = samples
            .iter()
            .filter(|(x, y)| self.predict(&x[..]) == *y)
            .count();
        hits as f64 / samples.len() as f64
    }
}

pub fn train_perceptron(samples: &[([f64; 2], i32)], lr: f64, epochs: usize) -> Perceptron {
    let inputs = samples.first().map(|(x, _)| x.len()).unwrap_or(2);
    let mut p = Perceptron::new(inputs, lr);
    p.fit(samples, epochs);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    const AND: [([f64; 2], i32); 4] = [
        ([0.0, 0.0], 0),
        ([0.0, 1.0], 0),
        ([1.0, 0.0], 0),
        ([1.0, 1.0], 1),
    ];
    const OR: [([f64; 2], i32); 4] = [
        ([0.0, 0.0], 0),
        ([0.0, 1.0], 1),
        ([1.0, 0.0], 1),
        ([1.0, 1.0], 1),
    ];
    const XOR: [([f64; 2], i32); 4] = [
        ([0.0, 0.0], 0),
        ([0.0, 1.0], 1),
        ([1.0, 0.0], 1),
        ([1.0, 1.0], 0),
    ];

    #[test]
    fn learns_linearly_separable_gates() {
        let and = train_perceptron(&AND, 0.1, 100);
        assert_eq!(and.accuracy(&AND), 1.0);
        assert_eq!(and.predict(&[1.0, 1.0]), 1);
        assert_eq!(and.predict(&[1.0, 0.0]), 0);

        let or = train_perceptron(&OR, 0.1, 100);
        assert_eq!(or.accuracy(&OR), 1.0);
        assert_eq!(or.predict(&[0.0, 1.0]), 1);
    }

    #[test]
    fn xor_is_not_linearly_separable() {
        let mut p = train_perceptron(&XOR, 0.2, 200);
        // Even if weights are tuned, a single hyperplane cannot separate XOR.
        assert!(p.accuracy(&XOR) <= 0.75);
        // Multiple epochs still cannot exceed the 3/4 ceiling.
        p.fit(&XOR, 500);
        assert!(p.accuracy(&XOR) <= 0.75);
    }

    #[test]
    fn bias_and_weights_follow_the_update_rule() {
        let mut p = Perceptron::new(2, 0.5);
        // With zero weights and bias, prediction is 1; label 0 produces err -1.
        assert_eq!(p.predict(&[2.0, 1.0]), 1);
        let mistakes = p.train_epoch(&[([2.0, 1.0], 0)]);
        assert_eq!(mistakes, 1);
        assert_eq!(p.weights, vec![-1.0, -0.5]);
        assert_eq!(p.bias, -0.5);
        assert_eq!(p.predict(&[2.0, 1.0]), 0);
        assert_eq!(p.accuracy(&[([2.0, 1.0], 0)]), 1.0);
    }
}
