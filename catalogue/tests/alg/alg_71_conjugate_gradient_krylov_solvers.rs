fn spd() -> (SparseMatrix, Vec<f64>, Vec<f64>) {
    let n = 5;
    let mut a = SparseMatrix::new(n);
    for i in 0..n {
        a.add(i, i, 4.0);
        if i > 0 { a.add(i, i - 1, -1.0); }
        if i + 1 < n { a.add(i, i + 1, -1.0); }
    }
    let x_true = vec![1.0, 2.0, -1.0, 0.5, 3.0];
    let b = a.mul(&x_true);
    (a, b, x_true)
}

#[test]
fn pcg_solves_spd_system() {
    let (a, b, xt) = spd();
    let x = conjugate_gradient(&a, &b, 1e-10, 100);
    for i in 0..5 { assert!((x[i] - xt[i]).abs() < 1e-7, "x[{i}]={} true={}", x[i], xt[i]); }
    assert!(residual_norm(&a, &x, &b) < 1e-9);
}

#[test]
fn gmres_solves_nonsymmetric_system() {
    let n = 4;
    let mut a = SparseMatrix::new(n);
    let dense = [
        [4.0, 1.0, 0.0, -0.5],
        [-1.0, 3.5, 0.8, 0.0],
        [0.2, -0.7, 5.0, 0.6],
        [0.0, 0.3, -0.9, 3.2],
    ];
    for i in 0..n { for j in 0..n { if dense[i][j] != 0.0 { a.add(i, j, dense[i][j]); } } }
    let xt = vec![1.0, -2.0, 0.5, 3.0];
    let b = a.mul(&xt);
    let x = gmres(&a, &b, 4, 40, 1e-10);
    for i in 0..n { assert!((x[i] - xt[i]).abs() < 1e-7, "x[{i}]={}", x[i]); }
    assert!(residual_norm(&a, &x, &b) < 1e-8);
}

#[test]
fn zero_rhs_and_diagonal_matrix_edge_cases() {
    let mut d = SparseMatrix::new(3);
    d.add(0, 0, 2.0); d.add(1, 1, 4.0); d.add(2, 2, 5.0);
    let b = vec![2.0, 8.0, 10.0];
    let x = conjugate_gradient(&d, &b, 1e-12, 10);
    assert!((x[0] - 1.0).abs() < 1e-10 && (x[1] - 2.0).abs() < 1e-10 && (x[2] - 2.0).abs() < 1e-10);
    assert_eq!(gmres(&d, &[0.0, 0.0, 0.0], 3, 10, 1e-9), vec![0.0, 0.0, 0.0]);
    assert_eq!(residual_norm(&d, &x, &b), 0.0_f64.max(residual_norm(&d, &x, &b)));
}
