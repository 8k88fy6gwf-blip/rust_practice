//! 1D heat equation solver using Crank-Nicolson time stepping and Thomas algorithm.

pub fn thomas(lower: &[f64], diag: &[f64], upper: &[f64], rhs: &[f64]) -> Vec<f64> {
    let n = diag.len();
    assert!(n > 0 && lower.len() == n && upper.len() == n && rhs.len() == n);
    let mut c = vec![0.0; n];
    let mut d = vec![0.0; n];
    c[0] = if n > 1 { upper[0] / diag[0] } else { 0.0 };
    d[0] = rhs[0] / diag[0];
    for i in 1..n {
        let denom = diag[i] - lower[i] * c[i - 1];
        c[i] = if i + 1 < n { upper[i] / denom } else { 0.0 };
        d[i] = (rhs[i] - lower[i] * d[i - 1]) / denom;
    }
    let mut x = vec![0.0; n];
    x[n - 1] = d[n - 1];
    for i in (0..n - 1).rev() { x[i] = d[i] - c[i] * x[i + 1]; }
    x
}

#[derive(Debug, Clone)]
pub struct Heat1D { pub nx: usize, pub dx: f64, pub alpha: f64, pub u: Vec<f64> }

impl Heat1D {
    pub fn new(nx: usize, alpha: f64) -> Self {
        assert!(nx >= 3 && alpha > 0.0);
        Self { nx, dx: 1.0 / (nx - 1) as f64, alpha, u: vec![0.0; nx] }
    }
    pub fn set_dirichlet(&mut self, left: f64, right: f64) {
        let last = self.nx - 1;
        self.u[0] = left;
        self.u[last] = right;
    }
    pub fn set_values<F: Fn(f64) -> f64>(&mut self, f: F) {
        let (last, dx) = (self.nx - 1, self.dx);
        for i in 0..self.nx { self.u[i] = f(i as f64 * dx); }
    }
    pub fn step(&mut self, dt: f64) {
        assert!(dt > 0.0);
        let n = self.nx;
        let lambda = self.alpha * dt / (2.0 * self.dx * self.dx);
        let mut lower = vec![0.0; n];
        let mut diag = vec![0.0; n];
        let mut upper = vec![0.0; n];
        let mut rhs = vec![0.0; n];
        diag[0] = 1.0; rhs[0] = self.u[0];
        diag[n - 1] = 1.0; rhs[n - 1] = self.u[n - 1];
        for i in 1..n - 1 {
            lower[i] = -lambda;
            diag[i] = 1.0 + 2.0 * lambda;
            upper[i] = -lambda;
            rhs[i] = self.u[i] + lambda * (self.u[i - 1] - 2.0 * self.u[i] + self.u[i + 1]);
        }
        self.u = thomas(&lower, &diag, &upper, &rhs);
    }
    pub fn run(&mut self, dt: f64, steps: usize) {
        for _ in 0..steps { self.step(dt); }
    }
    pub fn max_value(&self) -> f64 { self.u.iter().copied().fold(f64::NEG_INFINITY, f64::max) }
    pub fn l2_norm(&self) -> f64 { self.u.iter().map(|x| x * x).sum::<f64>().sqrt() }
}
