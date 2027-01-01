//! Starter for Markowitz optimization and risk parity.

pub fn portfolio_variance(w: &[f64], cov: &[Vec<f64>]) -> f64 { todo!() }
pub fn marginal_risk(w: &[f64], cov: &[Vec<f64>]) -> Vec<f64> { todo!() }
pub fn sample_covariance(asset_returns: &[Vec<f64>]) -> Vec<Vec<f64>> { todo!() }
pub fn global_min_variance(cov: &[Vec<f64>], long_only: bool) -> Vec<f64> { todo!() }
pub fn max_sharpe_weights(mean: &[f64], cov: &[Vec<f64>], rf: f64, long_only: bool) -> Vec<f64> { todo!() }
pub fn risk_parity_weights(cov: &[Vec<f64>]) -> Vec<f64> { todo!() }
