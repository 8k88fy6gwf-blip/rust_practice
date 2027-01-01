//! Historical and parametric Value-at-Risk / Expected Shortfall, EWMA
//! volatility, and deterministic GARCH(1,1) estimation and forecasting.

pub fn norm_pdf(x: f64) -> f64 { (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() }

fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t
        - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    sign * y
}
pub fn norm_cdf(x: f64) -> f64 { 0.5 * (1.0 + erf_approx(x / std::f64::consts::SQRT_2)) }

pub fn norm_inv(p: f64) -> f64 {
    assert!(p > 0.0 && p < 1.0);
    let mut lo = -8.0;
    let mut hi = 8.0;
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if norm_cdf(mid) < p { lo = mid; } else { hi = mid; }
    }
    0.5 * (lo + hi)
}

pub fn historical_var_es(returns: &[f64], alpha: f64) -> (f64, f64) {
    assert!(!returns.is_empty() && alpha > 0.0 && alpha < 1.0);
    let mut losses: Vec<f64> = returns.iter().map(|r| -r).collect();
    losses.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let k = ((alpha * losses.len() as f64).ceil() as usize).clamp(1, losses.len());
    let var = losses[k - 1];
    let es = losses[..k].iter().sum::<f64>() / k as f64;
    (var, es)
}

pub fn parametric_var_es(mu: f64, sigma: f64, alpha: f64) -> (f64, f64) {
    assert!(sigma > 0.0 && alpha > 0.0 && alpha < 1.0);
    let z = norm_inv(1.0 - alpha);
    let var = -mu + sigma * z;
    let es = -mu + sigma * norm_pdf(z) / alpha;
    (var, es)
}

pub fn ewma_variance(returns: &[f64], lambda: f64, initial: Option<f64>) -> Vec<f64> {
    assert!(!returns.is_empty() && lambda > 0.0 && lambda < 1.0);
    let sample = {
        let mean = returns.iter().sum::<f64>() / returns.len() as f64;
        returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / returns.len() as f64
    };
    let mut var = initial.unwrap_or(sample).max(1e-12);
    let mut out = Vec::with_capacity(returns.len());
    for &r in returns {
        out.push(var);
        var = lambda * var + (1.0 - lambda) * r * r;
    }
    out
}

#[derive(Debug, Clone, Copy)]
pub struct Garch11 { pub mu: f64, pub omega: f64, pub alpha: f64, pub beta: f64 }

impl Garch11 {
    pub fn persistence(&self) -> f64 { self.alpha + self.beta }
    pub fn long_run_variance(&self) -> f64 { self.omega / (1.0 - self.persistence()).max(1e-9) }

    pub fn conditional_variances(&self, returns: &[f64]) -> Vec<f64> {
        let mut out = Vec::with_capacity(returns.len());
        let mut sigma2 = self.long_run_variance();
        for &r in returns {
            let e = r - self.mu;
            out.push(sigma2);
            sigma2 = self.omega + self.alpha * e * e + self.beta * sigma2;
        }
        out
    }

    pub fn forecast(&self, returns: &[f64], horizon: usize) -> Vec<f64> {
        let last_var = *self.conditional_variances(returns).last().unwrap_or(&self.long_run_variance());
        let last_resid = returns.last().map(|r| r - self.mu).unwrap_or(0.0);
        let mut v = self.omega + self.alpha * last_resid * last_resid + self.beta * last_var;
        let mut out = Vec::with_capacity(horizon);
        for _ in 0..horizon {
            out.push(v);
            v = self.omega + self.persistence() * v;
        }
        out
    }
}

fn neg_loglik(returns: &[f64], mu: f64, omega: f64, alpha: f64, beta: f64, init_var: f64) -> f64 {
    let mut sigma2 = init_var;
    let mut nll = 0.0;
    for &r in returns {
        let e = r - mu;
        sigma2 = omega + alpha * e * e + beta * sigma2;
        if sigma2 <= 1e-14 || !sigma2.is_finite() { return f64::INFINITY; }
        nll += sigma2.ln() + e * e / sigma2;
    }
    0.5 * nll
}

pub fn garch_fit(returns: &[f64]) -> Garch11 {
    assert!(returns.len() >= 10);
    let n = returns.len() as f64;
    let mu = returns.iter().sum::<f64>() / n;
    let sample_var = returns.iter().map(|r| (r - mu).powi(2)).sum::<f64>() / n;
    assert!(sample_var > 0.0);
    let mut best = Garch11 { mu, omega: sample_var * 0.05, alpha: 0.05, beta: 0.90 };
    let mut best_nll = f64::INFINITY;
    for ai in 0..=12 {
        let alpha = 0.01 + ai as f64 * 0.02;
        for bi in 0..=12 {
            let beta = 0.50 + bi as f64 * 0.04;
            if alpha + beta >= 0.995 { continue; }
            let omega = sample_var * (1.0 - alpha - beta);
            let nll = neg_loglik(returns, mu, omega, alpha, beta, sample_var);
            if nll < best_nll {
                best_nll = nll;
                best = Garch11 { mu, omega, alpha, beta };
            }
        }
    }
    best
}
