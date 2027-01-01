//! Gaussian mixture model with diagonal covariance trained by expectation-maximization.

#[derive(Debug, Clone)]
pub struct GaussianMixture {
    pub weights: Vec<f64>,
    pub means: Vec<Vec<f64>>,
    pub variances: Vec<Vec<f64>>,
}

fn log_gaussian(x: &[f64], mean: &[f64], var: &[f64]) -> f64 {
    let d = x.len() as f64;
    let mut acc = -0.5 * d * (2.0 * std::f64::consts::PI).ln();
    for j in 0..x.len() {
        let v = var[j].max(1e-12);
        acc -= 0.5 * (v.ln() + (x[j] - mean[j]).powi(2) / v);
    }
    acc
}

fn logsumexp(values: &[f64]) -> f64 {
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !max.is_finite() { return f64::NEG_INFINITY; }
    max + values.iter().map(|v| (v - max).exp()).sum::<f64>().ln()
}

impl GaussianMixture {
    pub fn responsibilities(&self, x: &[f64]) -> Vec<f64> {
        let logs: Vec<f64> = (0..self.weights.len()).map(|k| {
            self.weights[k].max(1e-300).ln() + log_gaussian(x, &self.means[k], &self.variances[k])
        }).collect();
        let denom = logsumexp(&logs);
        logs.into_iter().map(|l| (l - denom).exp()).collect()
    }
    pub fn predict(&self, x: &[f64]) -> usize {
        let r = self.responsibilities(x);
        let mut best = 0;
        for k in 1..r.len() { if r[k] > r[best] { best = k; } }
        best
    }
    pub fn log_likelihood(&self, data: &[Vec<f64>]) -> f64 {
        data.iter().map(|x| {
            let logs: Vec<f64> = (0..self.weights.len()).map(|k| {
                self.weights[k].max(1e-300).ln() + log_gaussian(x, &self.means[k], &self.variances[k])
            }).collect();
            logsumexp(&logs)
        }).sum()
    }
    pub fn fit(data: &[Vec<f64>], k: usize, iterations: usize, seed: u64) -> Self {
        assert!(!data.is_empty() && k >= 1 && k <= data.len());
        let n = data.len();
        let d = data[0].len();
        let offset = (seed as usize) % n;
        let mut means: Vec<Vec<f64>> = (0..k).map(|i| data[(offset + i * n / k) % n].clone()).collect();
        let mut global_mean = vec![0.0; d];
        for row in data { for j in 0..d { global_mean[j] += row[j]; } }
        for v in &mut global_mean { *v /= n as f64; }
        let mut global_var = vec![0.0; d];
        for row in data { for j in 0..d { global_var[j] += (row[j] - global_mean[j]).powi(2); } }
        for v in &mut global_var { *v = (*v / n as f64).max(1e-4); }
        let mut variances = vec![global_var; k];
        let mut weights = vec![1.0 / k as f64; k];
        let mut resp = vec![vec![0.0; k]; n];
        for _ in 0..iterations {
            let model = GaussianMixture { weights: weights.clone(), means: means.clone(), variances: variances.clone() };
            for i in 0..n { resp[i] = model.responsibilities(&data[i]); }
            let mut nk = vec![0.0; k];
            let mut mean_sums = vec![vec![0.0; d]; k];
            for i in 0..n {
                for c in 0..k {
                    nk[c] += resp[i][c];
                    for j in 0..d { mean_sums[c][j] += resp[i][c] * data[i][j]; }
                }
            }
            for c in 0..k {
                if nk[c] < 1e-8 {
                    let fallback = (offset + c * n / k) % n;
                    means[c] = data[fallback].clone();
                    weights[c] = 1e-6;
                    continue;
                }
                weights[c] = nk[c] / n as f64;
                for j in 0..d { means[c][j] = mean_sums[c][j] / nk[c]; }
                let mut var = vec![0.0; d];
                for i in 0..n {
                    for j in 0..d { var[j] += resp[i][c] * (data[i][j] - means[c][j]).powi(2); }
                }
                for j in 0..d { variances[c][j] = (var[j] / nk[c]).max(1e-6); }
            }
            let total: f64 = weights.iter().sum();
            for w in &mut weights { *w /= total; }
        }
        GaussianMixture { weights, means, variances }
    }
    pub fn n_components(&self) -> usize { self.weights.len() }
}
