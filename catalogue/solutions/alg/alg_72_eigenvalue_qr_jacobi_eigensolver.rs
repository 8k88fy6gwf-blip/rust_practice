//! Symmetric Jacobi eigensolver, shifted QR iteration, and power/inverse
//! iteration for dominant / shifted eigenvalues.

pub type Matrix = Vec<Vec<f64>>;

#[derive(Debug, Clone)]
pub struct Eigen { pub values: Vec<f64>, pub vectors: Vec<Vec<f64>> }

fn matmul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Matrix {
    let n = a.len();
    let mut c = vec![vec![0.0; n]; n];
    for i in 0..n { for k in 0..n { for j in 0..n { c[i][j] += a[i][k] * b[k][j]; } } }
    c
}

pub fn jacobi_eigen_symmetric(a: &[Vec<f64>], max_sweeps: usize, tol: f64) -> Eigen {
    let n = a.len();
    let mut m: Matrix = a.to_vec();
    let mut v: Matrix = vec![vec![0.0; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    for _ in 0..max_sweeps {
        let mut off = 0.0;
        for p in 0..n { for q in p + 1..n { off += m[p][q] * m[p][q]; } }
        if off.sqrt() < tol { break; }
        for p in 0..n {
            for q in p + 1..n {
                let apq = m[p][q];
                if apq.abs() < 1e-15 { continue; }
                let theta = 0.5 * (2.0 * apq).atan2(m[q][q] - m[p][p]);
                let c = theta.cos();
                let s = theta.sin();
                let app = m[p][p];
                let aqq = m[q][q];
                for k in 0..n {
                    if k != p && k != q {
                        let akp = m[k][p];
                        let akq = m[k][q];
                        m[k][p] = c * akp - s * akq;
                        m[p][k] = m[k][p];
                        m[k][q] = s * akp + c * akq;
                        m[q][k] = m[k][q];
                    }
                }
                m[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq;
                m[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq;
                m[p][q] = 0.0;
                m[q][p] = 0.0;
                for k in 0..n {
                    let vkp = v[k][p];
                    let vkq = v[k][q];
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut pairs: Vec<(f64, usize)> = (0..n).map(|i| (m[i][i], i)).collect();
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let values: Vec<f64> = pairs.iter().map(|x| x.0).collect();
    let vectors: Vec<Vec<f64>> = pairs.iter().map(|&(_, idx)| (0..n).map(|r| v[r][idx]).collect()).collect();
    Eigen { values, vectors }
}

fn qr_decompose(a: &Matrix) -> (Matrix, Matrix) {
    let n = a.len();
    let mut q = vec![vec![0.0; n]; n];
    let mut r = vec![vec![0.0; n]; n];
    for j in 0..n {
        let mut col: Vec<f64> = (0..n).map(|i| a[i][j]).collect();
        for i in 0..j {
            let dot: f64 = (0..n).map(|k| q[k][i] * col[k]).sum();
            r[i][j] = dot;
            for k in 0..n { col[k] -= dot * q[k][i]; }
        }
        let norm = col.iter().map(|x| x * x).sum::<f64>().sqrt();
        r[j][j] = norm;
        if norm > 1e-15 {
            for k in 0..n { q[k][j] = col[k] / norm; }
        } else {
            q[j][j] = 1.0;
        }
    }
    (q, r)
}

/// Shifted QR iteration returning diagonal estimates (intended for symmetric
/// or otherwise normal matrices with real spectrum).
pub fn qr_eigenvalues(a: &[Vec<f64>], max_iter: usize) -> Vec<f64> {
    let n = a.len();
    let mut m: Matrix = a.to_vec();
    for _ in 0..max_iter {
        let mu = if n >= 2 { m[n - 1][n - 1] } else { break };
        let mut b = m.clone();
        for i in 0..n { b[i][i] -= mu; }
        let (q, r) = qr_decompose(&b);
        let mut next = matmul(&r, &q);
        for i in 0..n { next[i][i] += mu; }
        let mut off = 0.0;
        for i in 0..n { for j in 0..n { if i != j { off += next[i][j] * next[i][j]; } } }
        m = next;
        if off.sqrt() < 1e-11 { break; }
    }
    (0..n).map(|i| m[i][i]).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn norm(a: &[f64]) -> f64 { dot(a, a).sqrt() }
fn matvec(a: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    a.iter().map(|row| row.iter().zip(x).map(|(v, xj)| v * xj).sum()).collect()
}
fn rayleigh(a: &[Vec<f64>], v: &[f64]) -> f64 {
    let av = matvec(a, v);
    dot(v, &av) / dot(v, v)
}

pub fn power_iteration(a: &[Vec<f64>], iters: usize) -> (f64, Vec<f64>) {
    let n = a.len();
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    for _ in 0..iters {
        let w = matvec(a, &v);
        let nm = norm(&w);
        if nm < 1e-15 { break; }
        v = w.iter().map(|x| x / nm).collect();
    }
    (rayleigh(a, &v), v)
}

fn solve_linear(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut m: Matrix = a.to_vec();
    let mut x = b.to_vec();
    for col in 0..n {
        let mut pivot = col;
        for r in col + 1..n { if m[r][col].abs() > m[pivot][col].abs() { pivot = r; } }
        if m[pivot][col].abs() < 1e-14 { return None; }
        m.swap(col, pivot); x.swap(col, pivot);
        let diag = m[col][col];
        for j in col..n { m[col][j] /= diag; }
        x[col] /= diag;
        for r in 0..n {
            if r != col {
                let f = m[r][col];
                for j in col..n { m[r][j] -= f * m[col][j]; }
                x[r] -= f * x[col];
            }
        }
    }
    Some(x)
}

pub fn inverse_iteration(a: &[Vec<f64>], sigma: f64, iters: usize) -> Option<(f64, Vec<f64>)> {
    let n = a.len();
    let mut shifted = a.to_vec();
    for i in 0..n { shifted[i][i] -= sigma; }
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    for _ in 0..iters {
        let w = solve_linear(&shifted, &v)?;
        let nm = norm(&w);
        if nm < 1e-18 { break; }
        v = w.iter().map(|x| x / nm).collect();
    }
    Some((rayleigh(a, &v), v))
}
