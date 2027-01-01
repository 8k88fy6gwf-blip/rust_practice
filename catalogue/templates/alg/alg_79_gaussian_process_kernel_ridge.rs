//! Starter for Gaussian processes and kernel ridge regression.

#[derive(Debug, Clone, Copy)]
pub enum Kernel { Rbf(f64), Matern32(f64) }
impl Kernel { pub fn eval(&self, a: &[f64], b: &[f64]) -> f64 { todo!() } }

pub fn rbf_kernel(a: &[f64], b: &[f64], length_scale: f64) -> f64 { todo!() }
pub fn matern32_kernel(a: &[f64], b: &[f64], length_scale: f64) -> f64 { todo!() }
pub fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> { todo!() }
pub fn cholesky_solve(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> { todo!() }

#[derive(Debug, Clone)]
pub struct GaussianProcess {
    pub x: Vec<Vec<f64>>,
    pub alpha: Vec<f64>,
    pub l: Vec<Vec<f64>>,
    pub kernel: Kernel,
    pub noise: f64,
}
impl GaussianProcess {
    pub fn fit(x: &[Vec<f64>], y: &[f64], kernel: Kernel, noise: f64) -> Option<Self> { todo!() }
    pub fn predict(&self, x: &[f64]) -> (f64, f64) { todo!() }
    pub fn log_marginal_likelihood(&self, y: &[f64]) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct KernelRidge { pub x: Vec<Vec<f64>>, pub alpha: Vec<f64>, pub kernel: Kernel }
impl KernelRidge {
    pub fn fit(x: &[Vec<f64>], y: &[f64], kernel: Kernel, lambda: f64) -> Option<Self> { todo!() }
    pub fn predict(&self, x: &[f64]) -> f64 { todo!() }
}
