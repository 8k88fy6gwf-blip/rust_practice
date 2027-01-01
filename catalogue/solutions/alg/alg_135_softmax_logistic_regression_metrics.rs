//! Binary logistic regression, multiclass softmax regression and classification metrics.

pub fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 { 1.0 / (1.0 + (-z).exp()) } else { let e = z.exp(); e / (1.0 + e) }
}

#[derive(Debug, Clone)]
pub struct LogisticRegression { pub weights: Vec<f64>, pub bias: f64 }

impl LogisticRegression {
    pub fn fit(x: &[Vec<f64>], y: &[usize], lr: f64, epochs: usize, l2: f64) -> Self {
        assert!(!x.is_empty() && x.len() == y.len());
        let d = x[0].len();
        let mut w = vec![0.0; d];
        let mut b = 0.0;
        let n = x.len() as f64;
        for _ in 0..epochs {
            let mut gw = vec![0.0; d];
            let mut gb = 0.0;
            for (row, &label) in x.iter().zip(y) {
                let pred = sigmoid(w.iter().zip(row).map(|(wi, xi)| wi * xi).sum::<f64>() + b);
                let err = pred - label as f64;
                for j in 0..d { gw[j] += err * row[j]; }
                gb += err;
            }
            for j in 0..d { w[j] -= lr * (gw[j] / n + l2 * w[j]); }
            b -= lr * gb / n;
        }
        Self { weights: w, bias: b }
    }
    pub fn predict_proba(&self, x: &[f64]) -> f64 {
        sigmoid(self.weights.iter().zip(x).map(|(w, v)| w * v).sum::<f64>() + self.bias)
    }
    pub fn predict(&self, x: &[f64]) -> usize { if self.predict_proba(x) >= 0.5 { 1 } else { 0 } }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 {
        if y.is_empty() { return 0.0; }
        x.iter().zip(y).filter(|(row, &label)| self.predict(row) == label).count() as f64 / y.len() as f64
    }
}

pub fn softmax(logits: &[f64]) -> Vec<f64> {
    let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = logits.iter().map(|v| (v - max).exp()).collect();
    let sum: f64 = exps.iter().sum();
    exps.into_iter().map(|v| v / sum).collect()
}

#[derive(Debug, Clone)]
pub struct SoftmaxRegression { pub weights: Vec<Vec<f64>>, pub biases: Vec<f64>, pub classes: usize }

impl SoftmaxRegression {
    pub fn fit(x: &[Vec<f64>], y: &[usize], classes: usize, lr: f64, epochs: usize, l2: f64) -> Self {
        assert!(!x.is_empty() && x.len() == y.len() && classes >= 2);
        let d = x[0].len();
        let mut weights = vec![vec![0.0; d]; classes];
        let mut biases = vec![0.0; classes];
        let n = x.len() as f64;
        for _ in 0..epochs {
            let mut gw = vec![vec![0.0; d]; classes];
            let mut gb = vec![0.0; classes];
            for (row, &label) in x.iter().zip(y) {
                let logits: Vec<f64> = (0..classes).map(|c| {
                    biases[c] + weights[c].iter().zip(row).map(|(w, v)| w * v).sum::<f64>()
                }).collect();
                let probs = softmax(&logits);
                for c in 0..classes {
                    let err = probs[c] - if c == label { 1.0 } else { 0.0 };
                    for j in 0..d { gw[c][j] += err * row[j]; }
                    gb[c] += err;
                }
            }
            for c in 0..classes {
                for j in 0..d { weights[c][j] -= lr * (gw[c][j] / n + l2 * weights[c][j]); }
                biases[c] -= lr * gb[c] / n;
            }
        }
        Self { weights, biases, classes }
    }
    pub fn predict_proba(&self, x: &[f64]) -> Vec<f64> {
        let logits: Vec<f64> = (0..self.classes).map(|c| {
            self.biases[c] + self.weights[c].iter().zip(x).map(|(w, v)| w * v).sum::<f64>()
        }).collect();
        softmax(&logits)
    }
    pub fn predict(&self, x: &[f64]) -> usize {
        let p = self.predict_proba(x);
        let mut best = 0;
        for c in 1..self.classes { if p[c] > p[best] { best = c; } }
        best
    }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 {
        if y.is_empty() { return 0.0; }
        x.iter().zip(y).filter(|(row, &label)| self.predict(row) == label).count() as f64 / y.len() as f64
    }
}

pub fn accuracy(y_true: &[usize], y_pred: &[usize]) -> f64 {
    if y_true.is_empty() { return 0.0; }
    y_true.iter().zip(y_pred).filter(|(a, b)| a == b).count() as f64 / y_true.len() as f64
}

pub fn log_loss(y_true: &[usize], probs: &[f64]) -> f64 {
    assert_eq!(y_true.len(), probs.len());
    if y_true.is_empty() { return 0.0; }
    let eps = 1e-12;
    let sum: f64 = y_true.iter().zip(probs).map(|(&y, &p)| {
        let p1 = p.clamp(eps, 1.0 - eps);
        if y == 1 { -p1.ln() } else { -(1.0 - p1).ln() }
    }).sum();
    sum / y_true.len() as f64
}

pub fn roc_auc(y_true: &[usize], scores: &[f64]) -> f64 {
    assert_eq!(y_true.len(), scores.len());
    let positives: Vec<usize> = y_true.iter().enumerate().filter(|(_, &y)| y == 1).map(|(i, _)| i).collect();
    let negatives: Vec<usize> = y_true.iter().enumerate().filter(|(_, &y)| y == 0).map(|(i, _)| i).collect();
    if positives.is_empty() || negatives.is_empty() { return 0.5; }
    let mut wins = 0.0;
    for &p in &positives {
        for &n in &negatives {
            if scores[p] > scores[n] { wins += 1.0; }
            else if (scores[p] - scores[n]).abs() < 1e-12 { wins += 0.5; }
        }
    }
    wins / (positives.len() * negatives.len()) as f64
}

pub fn confusion_matrix(y_true: &[usize], y_pred: &[usize], classes: usize) -> Vec<Vec<usize>> {
    assert_eq!(y_true.len(), y_pred.len());
    let mut m = vec![vec![0usize; classes]; classes];
    for (&t, &p) in y_true.iter().zip(y_pred) { if t < classes && p < classes { m[t][p] += 1; } }
    m
}
