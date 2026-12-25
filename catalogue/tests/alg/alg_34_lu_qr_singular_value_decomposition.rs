#[test]
fn lu_solves_linear_system_requiring_pivoting() {
    // Zero on [0,0] forces partial pivoting.
    let a = [
        0.0, 2.0, 1.0,
        1.0, -2.0, -3.0,
        -1.0, 1.0, 2.0,
    ];
    let b = [1.0, 0.0, 3.0];
    let f = lu_decompose(&a, 3).expect("invertible matrix");
    let x = lu_solve(&f, &b);

    // Verify A * x == b
    for i in 0..3 {
        let lhs: f64 = (0..3).map(|j| a[i * 3 + j] * x[j]).sum();
        assert!((lhs - b[i]).abs() < 1e-10, "row {i}: {lhs} != {}", b[i]);
    }
}

#[test]
fn lu_determinant_matches_known_value() {
    let a = [
        2.0, 1.0, 1.0,
        4.0, 3.0, 3.0,
        8.0, 7.0, 9.0,
    ];
    let f = lu_decompose(&a, 3).unwrap();
    assert!((lu_det(&f) - 4.0).abs() < 1e-10);
}

#[test]
fn lu_detects_singular_matrix() {
    let singular = [
        1.0, 2.0, 3.0,
        2.0, 4.0, 6.0,
        7.0, 8.0, 9.0,
    ];
    assert!(lu_decompose(&singular, 3).is_none());
}
