//! Gaussian process regression and kernel ridge regression with RBF and
//! Matérn-3/2 kernels, Cholesky solves and log marginal likelihood.

#[derive(Debug, Clone, Copy)]
pub enum Kernel { Rbf(f64), Matern32(f64) }

impl Kernel {
    pub fn eval(&self, a: &[f64], b: &[f64]) -> f64 {
        let d2: f64 = a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum();
        match *self {
            Kernel::Rbf(l) => (-d2 / (2.0 * l * l)).exp(),
            Kernel::Matern32(l) => {
                let r = 3.0f64.sqrt() * d2.sqrt() / l;
                (1.0 + r) * (-r).exp()
            }
        }
    }
}

pub fn rbf_kernel(a: &[f64], b: &[f64], length_scale: f64) -> f64 {
    Kernel::Rbf(length_scale).eval(a, b)
}

pub fn matern32_kernel(a: &[f64], b: &[f64], length_scale: f64) -> f64 {
    Kernel::Matern32(length_scale).eval(a, b)
}

pub fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i][j];
            for k in 0..j { sum -= l[i][k] * l[j][k]; }
            if i == j {
                if sum <= 0.0 || !sum.is_finite() { return None; }
                l[i][j] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }
    Some(l)
}

pub fn cholesky_solve(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut y = vec![0.0; n];
    for i in 0..n {
        let mut s = b[i];
        for j in 0..i { s -= l[i][j] * y[j]; }
        y[i] = s / l[i][i];
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = y[i];
        for j in i + 1..n { s -= l[j][i] * x[j]; }
        x[i] = s / l[i][i];
    }
    x
}

#[derive(Debug, Clone)]
pub struct GaussianProcess {
    pub x: Vec<Vec<f64>>,
    pub alpha: Vec<f64>,
    pub l: Vec<Vec<f64>>,
    pub kernel: Kernel,
    pub noise: f64,
}

impl GaussianProcess {
    pub fn fit(x: &[Vec<f64>], y: &[f64], kernel: Kernel, noise: f64) -> Option<Self> {
        assert_eq!(x.len(), y.len());
        let n = x.len();
        let mut k = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                k[i][j] = kernel.eval(&x[i], &x[j]);
                if i == j { k[i][j] += noise; }
            }
        }
        let l = cholesky(&k)?;
        let alpha = cholesky_solve(&l, y);
        Some(Self { x: x.to_vec(), alpha, l, kernel, noise })
    }

    pub fn predict(&self, x: &[f64]) -> (f64, f64) {
        let ks: Vec<f64> = self.x.iter().map(|xi| self.kernel.eval(xi, x)).collect();
        let mean: f64 = ks.iter().zip(&self.alpha).map(|(a, b)| a * b).sum();
        let v = cholesky_solve(&self.l, &ks);
        let kxx = self.kernel.eval(x, x);
        let variance = (kxx - ks.iter().zip(&v).map(|(a, b)| a * b).sum::<f64>()).max(0.0);
        (mean, variance)
    }

    pub fn log_marginal_likelihood(&self, y: &[f64]) -> f64 {
        let n = y.len() as f64;
        let alpha_y: f64 = y.iter().zip(&self.alpha).map(|(a, b)| a * b).sum();
        let logdet: f64 = self.l.iter().enumerate().map(|(i, row)| row[i].ln()).sum::<f64>() * 2.0;
        -0.5 * (alpha_y + logdet + n * (2.0 * std::f64::consts::PI).ln())
    }
}

#[derive(Debug, Clone)]
pub struct KernelRidge {
    pub x: Vec<Vec<f64>>,
    pub alpha: Vec<f64>,
    pub kernel: Kernel,
}

impl KernelRidge {
    pub fn fit(x: &[Vec<f64>], y: &[f64], kernel: Kernel, lambda: f64) -> Option<Self> {
        assert_eq!(x.len(), y.len());
        let n = x.len();
        let mut k = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                k[i][j] = kernel.eval(&x[i], &x[j]);
                if i == j { k[i][j] += lambda; }
            }
        }
        let l = cholesky(&k)?;
        let alpha = cholesky_solve(&l, y);
        Some(Self { x: x.to_vec(), alpha, kernel })
    }
    pub fn predict(&self, x: &[f64]) -> f64 {
        self.x.iter().zip(&self.alpha).map(|(xi, a)| self.kernel.eval(xi, x) * a).sum()
    }
}
