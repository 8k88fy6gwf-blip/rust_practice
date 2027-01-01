//! Starter for VaR, Expected Shortfall, EWMA, and GARCH volatility.

pub fn norm_pdf(x: f64) -> f64 { todo!() }
pub fn norm_cdf(x: f64) -> f64 { todo!() }
pub fn norm_inv(p: f64) -> f64 { todo!() }
pub fn historical_var_es(returns: &[f64], alpha: f64) -> (f64, f64) { todo!() }
pub fn parametric_var_es(mu: f64, sigma: f64, alpha: f64) -> (f64, f64) { todo!() }
pub fn ewma_variance(returns: &[f64], lambda: f64, initial: Option<f64>) -> Vec<f64> { todo!() }

#[derive(Debug, Clone, Copy)]
pub struct Garch11 { pub mu: f64, pub omega: f64, pub alpha: f64, pub beta: f64 }
impl Garch11 {
    pub fn persistence(&self) -> f64 { todo!() }
    pub fn long_run_variance(&self) -> f64 { todo!() }
    pub fn conditional_variances(&self, returns: &[f64]) -> Vec<f64> { todo!() }
    pub fn forecast(&self, returns: &[f64], horizon: usize) -> Vec<f64> { todo!() }
}
pub fn garch_fit(returns: &[f64]) -> Garch11 { todo!() }
