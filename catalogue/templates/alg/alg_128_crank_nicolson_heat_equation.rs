//! Starter for Crank-Nicolson heat equation solver.

pub fn thomas(lower: &[f64], diag: &[f64], upper: &[f64], rhs: &[f64]) -> Vec<f64> { todo!() }
#[derive(Debug, Clone)]
pub struct Heat1D { pub nx: usize, pub dx: f64, pub alpha: f64, pub u: Vec<f64> }
impl Heat1D {
    pub fn new(nx: usize, alpha: f64) -> Self { todo!() }
    pub fn set_dirichlet(&mut self, left: f64, right: f64) { todo!() }
    pub fn set_values<F: Fn(f64) -> f64>(&mut self, f: F) { todo!() }
    pub fn step(&mut self, dt: f64) { todo!() }
    pub fn run(&mut self, dt: f64, steps: usize) { todo!() }
    pub fn max_value(&self) -> f64 { todo!() }
    pub fn l2_norm(&self) -> f64 { todo!() }
}
