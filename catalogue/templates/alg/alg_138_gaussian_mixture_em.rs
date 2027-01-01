//! Starter for Gaussian mixture EM.

#[derive(Debug, Clone)]
pub struct GaussianMixture { pub weights: Vec<f64>, pub means: Vec<Vec<f64>>, pub variances: Vec<Vec<f64>> }
impl GaussianMixture {
    pub fn responsibilities(&self, x: &[f64]) -> Vec<f64> { todo!() }
    pub fn predict(&self, x: &[f64]) -> usize { todo!() }
    pub fn log_likelihood(&self, data: &[Vec<f64>]) -> f64 { todo!() }
    pub fn fit(data: &[Vec<f64>], k: usize, iterations: usize, seed: u64) -> Self { todo!() }
    pub fn n_components(&self) -> usize { todo!() }
}
