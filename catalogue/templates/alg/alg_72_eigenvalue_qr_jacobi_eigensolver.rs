//! Starter for Jacobi/QR eigen solvers and power iteration.

pub type Matrix = Vec<Vec<f64>>;
#[derive(Debug, Clone)]
pub struct Eigen { pub values: Vec<f64>, pub vectors: Vec<Vec<f64>> }

pub fn jacobi_eigen_symmetric(a: &[Vec<f64>], max_sweeps: usize, tol: f64) -> Eigen { todo!() }
pub fn qr_eigenvalues(a: &[Vec<f64>], max_iter: usize) -> Vec<f64> { todo!() }
pub fn power_iteration(a: &[Vec<f64>], iters: usize) -> (f64, Vec<f64>) { todo!() }
pub fn inverse_iteration(a: &[Vec<f64>], sigma: f64, iters: usize) -> Option<(f64, Vec<f64>)> { todo!() }
