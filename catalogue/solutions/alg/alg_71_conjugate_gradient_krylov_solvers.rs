//! Sparse CSR-like matrix helper, Jacobi-preconditioned Conjugate Gradient
//! for SPD systems, and restarted GMRES(m) with Givens rotations.

#[derive(Debug, Clone)]
pub struct SparseMatrix {
    pub n: usize,
    pub rows: Vec<Vec<(usize, f64)>>,
}

impl SparseMatrix {
    pub fn new(n: usize) -> Self { Self { n, rows: vec![Vec::new(); n] } }
    pub fn add(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.n && col < self.n);
        self.rows[row].push((col, value));
    }
    pub fn mul(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.n);
        self.rows.iter().map(|row| row.iter().map(|&(j, v)| v * x[j]).sum()).collect()
    }
    pub fn diagonal(&self, i: usize) -> f64 {
        self.rows[i].iter().filter(|&&(j, _)| j == i).map(|&(_, v)| v).sum()
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn norm(a: &[f64]) -> f64 { dot(a, a).sqrt() }
pub fn residual_norm(a: &SparseMatrix, x: &[f64], b: &[f64]) -> f64 {
    let ax = a.mul(x);
    let r: Vec<f64> = b.iter().zip(&ax).map(|(bi, ai)| bi - ai).collect();
    norm(&r)
}

pub fn conjugate_gradient(a: &SparseMatrix, b: &[f64], tol: f64, max_iter: usize) -> Vec<f64> {
    let n = a.n;
    assert_eq!(b.len(), n);
    let mut x = vec![0.0; n];
    let mut r = b.to_vec();
    let inv_diag: Vec<f64> = (0..n).map(|i| {
        let d = a.diagonal(i);
        if d.abs() > 1e-14 { 1.0 / d } else { 1.0 }
    }).collect();
    let mut z: Vec<f64> = (0..n).map(|i| inv_diag[i] * r[i]).collect();
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    for _ in 0..max_iter {
        if norm(&r) <= tol { break; }
        let ap = a.mul(&p);
        let pap = dot(&p, &ap);
        if pap.abs() < 1e-30 { break; }
        let alpha = rz / pap;
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        if norm(&r) <= tol { break; }
        let z_new: Vec<f64> = (0..n).map(|i| inv_diag[i] * r[i]).collect();
        let rz_new = dot(&r, &z_new);
        let beta = if rz.abs() > 1e-30 { rz_new / rz } else { 0.0 };
        for i in 0..n { p[i] = z_new[i] + beta * p[i]; }
        z = z_new;
        rz = rz_new;
    }
    x
}

pub fn gmres(a: &SparseMatrix, b: &[f64], restart: usize, max_iter: usize, tol: f64) -> Vec<f64> {
    let n = a.n;
    assert_eq!(b.len(), n);
    assert!(restart > 0);
    let mut x = vec![0.0; n];
    let beta = norm(b);
    if beta <= tol { return x; }
    let mut total_steps = 0usize;
    while total_steps < max_iter {
        let m = restart.min(max_iter - total_steps);
        let mut v: Vec<Vec<f64>> = vec![vec![0.0; n]; m + 1];
        let r0: Vec<f64> = b.iter().enumerate().map(|(i, &bi)| bi - {
            let mut s = 0.0;
            for &(j, val) in &a.rows[i] { s += val * x[j]; }
            s
        }).collect();
        let beta = norm(&r0);
        if beta <= tol { break; }
        v[0] = r0.iter().map(|c| c / beta).collect();
        let mut h = vec![vec![0.0; m]; m + 1];
        let mut cs = vec![0.0; m];
        let mut sn = vec![0.0; m];
        let mut g = vec![0.0; m + 1];
        g[0] = beta;
        let mut k = 0usize;
        for j in 0..m {
            total_steps += 1;
            let mut w = a.mul(&v[j]);
            for i in 0..=j {
                let hij = dot(&w, &v[i]);
                h[i][j] = hij;
                for t in 0..n { w[t] -= hij * v[i][t]; }
            }
            let hnext = norm(&w);
            h[j + 1][j] = hnext;
            if hnext > 1e-15 {
                for t in 0..n { v[j + 1][t] = w[t] / hnext; }
            }
            for i in 0..j {
                let temp = cs[i] * h[i][j] + sn[i] * h[i + 1][j];
                h[i + 1][j] = -sn[i] * h[i][j] + cs[i] * h[i + 1][j];
                h[i][j] = temp;
            }
            let r = h[j][j].hypot(h[j + 1][j]);
            if r > 1e-30 {
                cs[j] = h[j][j] / r;
                sn[j] = h[j + 1][j] / r;
            } else {
                cs[j] = 1.0;
                sn[j] = 0.0;
            }
            h[j][j] = cs[j] * h[j][j] + sn[j] * h[j + 1][j];
            h[j + 1][j] = 0.0;
            g[j + 1] = -sn[j] * g[j];
            g[j] = cs[j] * g[j];
            k = j + 1;
            if g[j + 1].abs() < tol || hnext <= 1e-15 { break; }
        }
        let mut y = vec![0.0; k];
        for i in (0..k).rev() {
            let mut sum = g[i];
            for j in i + 1..k { sum -= h[i][j] * y[j]; }
            if h[i][i].abs() < 1e-30 { y[i] = 0.0; } else { y[i] = sum / h[i][i]; }
        }
        for i in 0..k {
            for t in 0..n { x[t] += y[i] * v[i][t]; }
        }
        if residual_norm(a, &x, b) <= tol { break; }
    }
    x
}
