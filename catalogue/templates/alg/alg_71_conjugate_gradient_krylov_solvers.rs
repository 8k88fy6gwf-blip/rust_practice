//! Starter for Conjugate Gradient and GMRES Krylov solvers.

#[derive(Debug, Clone)]
pub struct SparseMatrix { pub n: usize, pub rows: Vec<Vec<(usize, f64)>> }
impl SparseMatrix {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn add(&mut self, row: usize, col: usize, value: f64) { todo!() }
    pub fn mul(&self, x: &[f64]) -> Vec<f64> { todo!() }
    pub fn diagonal(&self, i: usize) -> f64 { todo!() }
}

pub fn residual_norm(a: &SparseMatrix, x: &[f64], b: &[f64]) -> f64 { todo!() }
pub fn conjugate_gradient(a: &SparseMatrix, b: &[f64], tol: f64, max_iter: usize) -> Vec<f64> { todo!() }
pub fn gmres(a: &SparseMatrix, b: &[f64], restart: usize, max_iter: usize, tol: f64) -> Vec<f64> { todo!() }
