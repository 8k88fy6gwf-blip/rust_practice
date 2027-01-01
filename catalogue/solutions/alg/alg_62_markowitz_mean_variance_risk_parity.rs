//! Mean-variance portfolio optimization (global minimum variance, maximum
//! Sharpe, long-only simplex projection) and equal-risk-contribution parity.

pub fn portfolio_variance(w: &[f64], cov: &[Vec<f64>]) -> f64 {
    let n = w.len();
    assert_eq!(cov.len(), n);
    let mut v = 0.0;
    for i in 0..n {
        for j in 0..n { v += w[i] * cov[i][j] * w[j]; }
    }
    v
}

pub fn marginal_risk(w: &[f64], cov: &[Vec<f64>]) -> Vec<f64> {
    (0..w.len()).map(|i| cov[i].iter().zip(w).map(|(c, wj)| c * wj).sum()).collect()
}

pub fn sample_covariance(asset_returns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = asset_returns.len();
    assert!(n > 0);
    let t = asset_returns[0].len();
    assert!(t > 1);
    let means: Vec<f64> = asset_returns.iter().map(|r| r.iter().sum::<f64>() / t as f64).collect();
    let mut cov = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut s = 0.0;
            for k in 0..t {
                s += (asset_returns[i][k] - means[i]) * (asset_returns[j][k] - means[j]);
            }
            let c = s / (t - 1) as f64;
            cov[i][j] = c;
            cov[j][i] = c;
        }
    }
    cov
}

fn solve_linear(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut m: Vec<Vec<f64>> = a.iter().map(|row| row.to_vec()).collect();
    let mut x = b.to_vec();
    for col in 0..n {
        let mut pivot = col;
        for r in col + 1..n {
            if m[r][col].abs() > m[pivot][col].abs() { pivot = r; }
        }
        if m[pivot][col].abs() < 1e-14 { return None; }
        m.swap(col, pivot); x.swap(col, pivot);
        let diag = m[col][col];
        for j in col..n { m[col][j] /= diag; }
        x[col] /= diag;
        for r in 0..n {
            if r != col {
                let factor = m[r][col];
                if factor != 0.0 {
                    for j in col..n { m[r][j] -= factor * m[col][j]; }
                    x[r] -= factor * x[col];
                }
            }
        }
    }
    Some(x)
}

fn project_simplex(v: &[f64]) -> Vec<f64> {
    let n = v.len();
    let mut u = v.to_vec();
    u.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let mut cssv = 0.0;
    let mut theta = 0.0;
    for i in 0..n {
        cssv += u[i];
        let t = (cssv - 1.0) / (i + 1) as f64;
        if u[i] - t > 0.0 { theta = t; }
    }
    v.iter().map(|&x| (x - theta).max(0.0)).collect()
}

fn min_variance_projected(cov: &[Vec<f64>]) -> Vec<f64> {
    let n = cov.len();
    let mut w = vec![1.0 / n as f64; n];
    let l = cov.iter().map(|row| row.iter().map(|v| v.abs()).sum::<f64>()).fold(0.0, f64::max).max(1e-9);
    let step = 0.9 / l;
    for _ in 0..20_000 {
        let g = marginal_risk(&w, cov);
        let cand: Vec<f64> = (0..n).map(|i| w[i] - step * 2.0 * g[i]).collect();
        let next = project_simplex(&cand);
        let diff: f64 = next.iter().zip(&w).map(|(a, b)| (a - b).abs()).sum();
        w = next;
        if diff < 1e-11 { break; }
    }
    w
}

pub fn global_min_variance(cov: &[Vec<f64>], long_only: bool) -> Vec<f64> {
    let n = cov.len();
    if !long_only {
        if let Some(x) = solve_linear(cov, &vec![1.0; n]) {
            let sum: f64 = x.iter().sum();
            if sum.abs() > 1e-12 { return x.iter().map(|v| v / sum).collect(); }
        }
    }
    min_variance_projected(cov)
}

fn sharpe(w: &[f64], mean: &[f64], cov: &[Vec<f64>], rf: f64) -> f64 {
    let ret: f64 = w.iter().zip(mean).map(|(wi, m)| wi * (m - rf)).sum();
    let vol = portfolio_variance(w, cov).max(1e-18).sqrt();
    ret / vol
}

pub fn max_sharpe_weights(mean: &[f64], cov: &[Vec<f64>], rf: f64, long_only: bool) -> Vec<f64> {
    let n = mean.len();
    if !long_only {
        let excess: Vec<f64> = mean.iter().map(|m| m - rf).collect();
        if let Some(y) = solve_linear(cov, &excess) {
            let sum: f64 = y.iter().sum();
            if sum.abs() > 1e-12 {
                let w: Vec<f64> = y.iter().map(|v| v / sum).collect();
                if w.iter().all(|v| v.is_finite()) { return w; }
            }
        }
    }
    let mut w = vec![1.0 / n as f64; n];
    let mut best = sharpe(&w, mean, cov, rf);
    let mut step = 0.25;
    for _ in 0..4000 {
        let ret: f64 = w.iter().zip(mean).map(|(wi, m)| wi * (m - rf)).sum();
        let var = portfolio_variance(&w, cov).max(1e-18);
        let vol = var.sqrt();
        let g: Vec<f64> = marginal_risk(&w, cov);
        let grad: Vec<f64> = (0..n)
            .map(|i| (mean[i] - rf) / vol - ret * g[i] / (vol * var))
            .collect();
        let norm = grad.iter().map(|v| v.abs()).fold(0.0, f64::max).max(1e-12);
        let cand: Vec<f64> = (0..n).map(|i| w[i] + step * grad[i] / norm).collect();
        let next = project_simplex(&cand);
        let s = sharpe(&next, mean, cov, rf);
        if s > best {
            w = next;
            best = s;
            step = (step * 1.1).min(0.5);
        } else {
            step *= 0.5;
            if step < 1e-9 { break; }
        }
    }
    w
}

pub fn risk_parity_weights(cov: &[Vec<f64>]) -> Vec<f64> {
    let n = cov.len();
    let mut w = vec![1.0 / n as f64; n];
    for _ in 0..5000 {
        let g = marginal_risk(&w, cov);
        let mut next: Vec<f64> = (0..n).map(|i| 1.0 / g[i].max(1e-18)).collect();
        let sum: f64 = next.iter().sum();
        for v in &mut next { *v /= sum; }
        let diff: f64 = next.iter().zip(&w).map(|(a, b)| (a - b).abs()).sum();
        w = next;
        if diff < 1e-12 { break; }
    }
    w
}
