//! Dense linear algebra lab: matrix-vector/matrix multiplication and a pivoted 2x2/3x3 solver.

pub type Mat = Vec<Vec<f64>>;

pub fn matmul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Mat {
    let n = a.len();
    let k = b.len();
    let m = b[0].len();
    let mut c = vec![vec![0.0; m]; n];
    for i in 0..n {
        for t in 0..k {
            for j in 0..m { c[i][j] += a[i][t] * b[t][j]; }
        }
    }
    c
}

pub fn solve(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut m: Mat = a.to_vec();
    let mut x = b.to_vec();
    for col in 0..n {
        let mut piv = col;
        for r in col + 1..n { if m[r][col].abs() > m[piv][col].abs() { piv = r; } }
        if m[piv][col].abs() < 1e-14 { return None; }
        m.swap(col, piv);
        x.swap(col, piv);
        for r in col + 1..n {
            let f = m[r][col] / m[col][col];
            for k in col..n { m[r][k] -= f * m[col][k]; }
            x[r] -= f * x[col];
        }
    }
    let mut sol = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = x[i];
        for j in i + 1..n { s -= m[i][j] * sol[j]; }
        sol[i] = s / m[i][i];
    }
    Some(sol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_spd_system() {
        let a = vec![vec![4.0, 1.0], vec![1.0, 3.0]];
        let x = solve(&a, &[1.0, 2.0]).unwrap();
        assert!((a[0][0] * x[0] + a[0][1] * x[1] - 1.0).abs() < 1e-12);
        assert!((a[1][0] * x[0] + a[1][1] * x[1] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn matmul_and_singular_detection() {
        let a = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let b = vec![vec![5.0, 6.0], vec![7.0, 8.0]];
        assert_eq!(matmul(&a, &b), vec![vec![19.0, 22.0], vec![43.0, 50.0]]);
        assert!(solve(&[vec![1.0, 2.0], vec![2.0, 4.0]], &[1.0, 1.0]).is_none());
    }
}
