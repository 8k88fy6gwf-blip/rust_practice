//! Discrete-time LQR via Riccati iteration and finite-horizon receding-horizon
//! MPC (unconstrained closed-form and box-constrained projected gradient).

pub type Mat = Vec<Vec<f64>>;

fn zeros(r: usize, c: usize) -> Mat { vec![vec![0.0; c]; r] }
fn eye(n: usize) -> Mat { let mut m = zeros(n, n); for i in 0..n { m[i][i] = 1.0; } m }
fn transpose(a: &[Vec<f64>]) -> Mat {
    if a.is_empty() { return Vec::new(); }
    let r = a.len(); let c = a[0].len();
    let mut t = zeros(c, r);
    for i in 0..r { for j in 0..c { t[j][i] = a[i][j]; } }
    t
}
fn mul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Mat {
    if a.is_empty() || b.is_empty() { return Vec::new(); }
    let n = a.len(); let k = a[0].len(); let m = b[0].len();
    assert_eq!(k, b.len(), "matrix dimension mismatch");
    let mut c = zeros(n, m);
    for i in 0..n { for t in 0..k { let v = a[i][t]; if v != 0.0 { for j in 0..m { c[i][j] += v * b[t][j]; } } } }
    c
}
fn add(a: &[Vec<f64>], b: &[Vec<f64>]) -> Mat {
    a.iter().zip(b).map(|(ra, rb)| ra.iter().zip(rb).map(|(x, y)| x + y).collect()).collect()
}
fn sub(a: &[Vec<f64>], b: &[Vec<f64>]) -> Mat {
    a.iter().zip(b).map(|(ra, rb)| ra.iter().zip(rb).map(|(x, y)| x - y).collect()).collect()
}
fn mat_vec(a: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    a.iter().map(|row| row.iter().zip(x).map(|(v, xi)| v * xi).sum()).collect()
}
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn max_abs(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    let mut m = 0.0f64;
    for (ra, rb) in a.iter().zip(b) { for (x, y) in ra.iter().zip(rb) { m = m.max((x - y).abs()); } }
    m
}

pub fn invert(a: &[Vec<f64>]) -> Option<Mat> {
    let n = a.len();
    if n == 0 || a.iter().any(|r| r.len() != n) { return None; }
    let mut aug = zeros(n, 2 * n);
    for i in 0..n { for j in 0..n { aug[i][j] = a[i][j]; } aug[i][n + i] = 1.0; }
    for col in 0..n {
        let mut pivot = col;
        for r in col + 1..n { if aug[r][col].abs() > aug[pivot][col].abs() { pivot = r; } }
        if aug[pivot][col].abs() < 1e-14 { return None; }
        aug.swap(col, pivot);
        let p = aug[col][col];
        for j in 0..2 * n { aug[col][j] /= p; }
        for r in 0..n {
            if r != col {
                let f = aug[r][col];
                if f != 0.0 { for j in 0..2 * n { aug[r][j] -= f * aug[col][j]; } }
            }
        }
    }
    Some((0..n).map(|i| aug[i][n..2 * n].to_vec()).collect())
}

/// Returns (stabilizing Riccati solution P, LQR gain K = (R+BᵀPB)^-1 BᵀPA).
pub fn dlqr(a: &[Vec<f64>], b: &[Vec<f64>], q: &[Vec<f64>], r: &[Vec<f64>]) -> Option<(Mat, Mat)> {
    let n = a.len();
    let m = b[0].len();
    if b.len() != n || q.len() != n || r.len() != m { return None; }
    let at = transpose(a);
    let bt = transpose(b);
    let mut p = q.to_vec();
    let mut k = zeros(m, n);
    for _ in 0..1000 {
        let p_a = mul(&p, a);
        let bt_pa = mul(&bt, &p_a);
        let bt_pb = mul(&bt, &mul(&p, b));
        let m_inv = invert(&add(r, &bt_pb))?;
        let new_k = mul(&m_inv, &bt_pa);
        let ap_a = mul(&at, &p_a);
        let corr = mul(&mul(&mul(&at, &mul(&p, b)), &m_inv), &bt_pa);
        let new_p = add(q, &sub(&ap_a, &corr));
        let diff = max_abs(&new_p, &p);
        p = new_p;
        k = new_k;
        if diff < 1e-11 { break; }
    }
    Some((p, k))
}

pub fn lqr_control(k: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    mat_vec(k, x).into_iter().map(|u| -u).collect()
}

/// Gain K_0 for a finite horizon of `horizon` control steps with terminal cost Q.
pub fn finite_horizon_gain(a: &Mat, b: &Mat, q: &Mat, r: &Mat, horizon: usize) -> Option<Mat> {
    let n = a.len();
    let m = b[0].len();
    let at = transpose(a);
    let bt = transpose(b);
    let mut p = q.clone();
    let mut k = zeros(m, n);
    for _ in 0..horizon.max(1) {
        let bt_pa = mul(&bt, &mul(&p, a));
        let bt_pb = mul(&bt, &mul(&p, b));
        let m_inv = invert(&add(r, &bt_pb))?;
        k = mul(&m_inv, &bt_pa);
        let ap_a = mul(&at, &mul(&p, a));
        let corr = mul(&mul(&mul(&at, &mul(&p, b)), &m_inv), &bt_pa);
        p = add(q, &sub(&ap_a, &corr));
    }
    Some(k)
}

fn step_state(a: &Mat, b: &Mat, x: &[f64], u: &[f64]) -> Vec<f64> {
    let ax = mat_vec(a, x);
    let bu = mat_vec(b, u);
    ax.iter().zip(&bu).map(|(p, q)| p + q).collect()
}

pub fn mpc_control(
    a: &Mat, b: &Mat, q: &Mat, r: &Mat, x0: &[f64], horizon: usize, steps: usize,
) -> Vec<Vec<f64>> {
    let k = finite_horizon_gain(a, b, q, r, horizon).unwrap_or_else(|| zeros(b[0].len(), a.len()));
    let mut states = Vec::with_capacity(steps + 1);
    let mut x = x0.to_vec();
    states.push(x.clone());
    for _ in 0..steps {
        let u = lqr_control(&k, &x);
        x = step_state(a, b, &x, &u);
        states.push(x.clone());
    }
    states
}

fn rollout_cost_grad(
    a: &Mat, b: &Mat, q: &Mat, r: &Mat, x0: &[f64], us: &[Vec<f64>],
) -> (f64, Vec<Vec<f64>>) {
    let h = us.len();
    let n = x0.len();
    let m = if h > 0 { us[0].len() } else { 0 };
    let mut xs = Vec::with_capacity(h + 1);
    let mut x = x0.to_vec();
    xs.push(x.clone());
    let mut cost = 0.0;
    for k in 0..h {
        let qx = mat_vec(q, &x);
        cost += dot(&x, &qx);
        let ru = mat_vec(r, &us[k]);
        cost += dot(&us[k], &ru);
        x = step_state(a, b, &x, &us[k]);
        xs.push(x.clone());
    }
    let qx = mat_vec(q, &x);
    cost += dot(&x, &qx);
    let mut lambda = mat_vec(q, &x).iter().map(|v| 2.0 * v).collect::<Vec<_>>();
    let at = transpose(a);
    let bt = transpose(b);
    let mut grad = vec![vec![0.0; m]; h];
    for k in (0..h).rev() {
        let bt_lam = mat_vec(&bt, &lambda);
        let ru = mat_vec(r, &us[k]);
        for j in 0..m { grad[k][j] = 2.0 * ru[j] + bt_lam[j]; }
        let at_lam = mat_vec(&at, &lambda);
        let qx = mat_vec(q, &xs[k]);
        let mut next_lam = vec![0.0; n];
        for i in 0..n { next_lam[i] = 2.0 * qx[i] + at_lam[i]; }
        lambda = next_lam;
    }
    (cost, grad)
}

pub fn mpc_control_constrained(
    a: &Mat, b: &Mat, q: &Mat, r: &Mat, x0: &[f64], horizon: usize, steps: usize, u_limit: f64,
) -> Vec<Vec<f64>> {
    let m = b[0].len();
    let mut states = Vec::with_capacity(steps + 1);
    let mut x = x0.to_vec();
    states.push(x.clone());
    for _ in 0..steps {
        let h = horizon.max(1);
        let mut us = vec![vec![0.0; m]; h];
        for _ in 0..120 {
            let (cost, grad) = rollout_cost_grad(a, b, q, r, &x, &us);
            let gnorm: f64 = grad.iter().flatten().map(|g| g * g).sum::<f64>().sqrt();
            if gnorm < 1e-7 { break; }
            let mut alpha = 0.5f64;
            let mut accepted = false;
            for _ in 0..12 {
                let mut cand = us.clone();
                for k in 0..h {
                    for j in 0..m {
                        cand[k][j] = (us[k][j] - alpha * grad[k][j]).clamp(-u_limit, u_limit);
                    }
                }
                let (new_cost, _) = rollout_cost_grad(a, b, q, r, &x, &cand);
                if new_cost <= cost - 1e-12 { us = cand; accepted = true; break; }
                alpha *= 0.5;
            }
            if !accepted { break; }
        }
        let u: Vec<f64> = us[0].iter().map(|&v| v.clamp(-u_limit, u_limit)).collect();
        x = step_state(a, b, &x, &u);
        states.push(x.clone());
    }
    states
}
