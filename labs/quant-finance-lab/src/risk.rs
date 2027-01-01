//! Risk analytics lab: historical VaR/ES, max drawdown and variance.

pub fn historical_var_es(returns: &[f64], alpha: f64) -> (f64, f64) {
    assert!(!returns.is_empty() && alpha > 0.0 && alpha < 1.0);
    let mut losses: Vec<f64> = returns.iter().map(|r| -r).collect();
    losses.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let k = ((alpha * losses.len() as f64).ceil() as usize).clamp(1, losses.len());
    let var = losses[k - 1];
    let es = losses[..k].iter().sum::<f64>() / k as f64;
    (var, es)
}

pub fn max_drawdown(equity: &[f64]) -> f64 {
    let mut peak = f64::NEG_INFINITY;
    let mut mdd = 0.0f64;
    for &v in equity {
        peak = peak.max(v);
        if peak > 0.0 { mdd = mdd.max((peak - v) / peak); }
    }
    mdd
}

pub fn portfolio_variance(weights: &[f64], covariance: &[Vec<f64>]) -> f64 {
    let n = weights.len();
    let mut v = 0.0;
    for i in 0..n { for j in 0..n { v += weights[i] * covariance[i][j] * weights[j]; } }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn es_is_at_least_var() {
        let returns = [-0.08, 0.01, -0.02, 0.03, -0.05, 0.0, 0.02];
        let (var, es) = historical_var_es(&returns, 0.25);
        assert!(es >= var && var > 0.0);
    }

    #[test]
    fn drawdown_and_variance() {
        assert!((max_drawdown(&[100.0, 120.0, 90.0, 110.0]) - 0.25).abs() < 1e-12);
        let cov = vec![vec![0.04, 0.01], vec![0.01, 0.09]];
        assert!((portfolio_variance(&[0.5, 0.5], &cov) - 0.0375).abs() < 1e-12);
    }
}
