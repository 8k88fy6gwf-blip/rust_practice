//! Starter for Almgren-Chriss optimal execution.

pub fn kappa(sigma: f64, eta: f64, lambda: f64) -> f64 { todo!() }
pub fn optimal_holdings(total: f64, periods: usize, sigma: f64, eta: f64, lambda: f64) -> Vec<f64> { todo!() }
pub fn optimal_trades(total: f64, periods: usize, sigma: f64, eta: f64, lambda: f64) -> Vec<f64> { todo!() }
pub fn expected_cost_variance(trades: &[f64], sigma: f64, eta: f64, gamma: f64) -> (f64, f64) { todo!() }
pub fn optimal_execution(total: f64, periods: usize, sigma: f64, eta: f64, gamma: f64, lambda: f64) -> (Vec<f64>, f64, f64) { todo!() }
pub fn efficient_frontier(total: f64, periods: usize, sigma: f64, eta: f64, gamma: f64, lambdas: &[f64]) -> Vec<(f64, f64, f64)> { todo!() }
