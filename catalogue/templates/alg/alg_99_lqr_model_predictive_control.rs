//! Starter for LQR and model predictive control.

pub type Mat = Vec<Vec<f64>>;
pub fn invert(a: &[Vec<f64>]) -> Option<Mat> { todo!() }
pub fn dlqr(a: &[Vec<f64>], b: &[Vec<f64>], q: &[Vec<f64>], r: &[Vec<f64>]) -> Option<(Mat, Mat)> { todo!() }
pub fn lqr_control(k: &[Vec<f64>], x: &[f64]) -> Vec<f64> { todo!() }
pub fn finite_horizon_gain(a: &Mat, b: &Mat, q: &Mat, r: &Mat, horizon: usize) -> Option<Mat> { todo!() }
pub fn mpc_control(a: &Mat, b: &Mat, q: &Mat, r: &Mat, x0: &[f64], horizon: usize, steps: usize) -> Vec<Vec<f64>> { todo!() }
pub fn mpc_control_constrained(a: &Mat, b: &Mat, q: &Mat, r: &Mat, x0: &[f64], horizon: usize, steps: usize, u_limit: f64) -> Vec<Vec<f64>> { todo!() }
