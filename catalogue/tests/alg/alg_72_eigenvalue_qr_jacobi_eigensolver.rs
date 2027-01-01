fn reconstruct(a: &[Vec<f64>], e: &Eigen) -> Vec<Vec<f64>> {
    let n = a.len();
    let mut r = vec![vec![0.0; n]; n];
    for k in 0..n {
        for i in 0..n { for j in 0..n { r[i][j] += e.values[k] * e.vectors[k][i] * e.vectors[k][j]; } }
    }
    r
}

#[test]
fn jacobi_diagonalizes_symmetric_matrix() {
    let a = vec![vec![4.0, 1.0, 0.5], vec![1.0, 3.0, -0.2], vec![0.5, -0.2, 2.0]];
    let e = jacobi_eigen_symmetric(&a, 100, 1e-12);
    assert_eq!(e.values.len(), 3);
    for (i, vals) in e.values.windows(2).enumerate() { assert!(vals[0] <= vals[1], "sorted {i}"); }
    let rec = reconstruct(&a, &e);
    for i in 0..3 { for j in 0..3 { assert!((rec[i][j] - a[i][j]).abs() < 1e-9, "rec[{i}][{j}] {}", rec[i][j]); } }
    for k in 0..3 {
        let v = &e.vectors[k];
        assert!((v.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-9);
        for l in k + 1..3 {
            let dot: f64 = v.iter().zip(&e.vectors[l]).map(|(x, y)| x * y).sum();
            assert!(dot.abs() < 1e-9);
        }
    }
}

#[test]
fn qr_and_power_iteration_agree_on_known_spectrum() {
    let a = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
    let e = jacobi_eigen_symmetric(&a, 50, 1e-12);
    let vals = qr_eigenvalues(&a, 1000);
    let mut sorted = vals.clone();
    sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
    for i in 0..2 { assert!((sorted[i] - e.values[i]).abs() < 1e-6, "qr {:?} vs jacobi {:?}", sorted, e.values); }
    let (lam, v) = power_iteration(&a, 500);
    assert!((lam - e.values[1]).abs() < 1e-6, "power lam {lam}");
    let av = vec![a[0][0] * v[0] + a[0][1] * v[1], a[1][0] * v[0] + a[1][1] * v[1]];
    for i in 0..2 { assert!((av[i] - lam * v[i]).abs() < 1e-6); }
    let (lam2, _) = inverse_iteration(&a, 1.0, 100).unwrap();
    assert!((lam2 - e.values[0]).abs() < 1e-5, "inverse lam2 {lam2}");
}

#[test]
fn diagonal_and_identity_edge_cases() {
    let a = vec![vec![5.0, 0.0], vec![0.0, -2.0]];
    let e = jacobi_eigen_symmetric(&a, 20, 1e-12);
    assert!((e.values[0] + 2.0).abs() < 1e-10 && (e.values[1] - 5.0).abs() < 1e-10);
    let id = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
    let (lam, _) = power_iteration(&id, 10);
    assert!((lam - 1.0).abs() < 1e-9);
    let q = qr_eigenvalues(&id, 10);
    assert!(q.iter().all(|v| (v - 1.0).abs() < 1e-12));
}
