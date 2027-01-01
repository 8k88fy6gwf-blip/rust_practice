use super::*;
use std::f64::consts::PI;

#[test]
fn thomas_solves_tridiagonal_system() {
    let lower = [0.0, -1.0, -1.0];
    let diag = [2.0, 2.0, 2.0];
    let upper = [-1.0, -1.0, 0.0];
    let rhs = [1.0, 0.0, 1.0];
    let x = thomas(&lower, &diag, &upper, &rhs);
    assert!((x[0] - 1.0).abs() < 1e-12);
    assert!((x[1] - 1.0).abs() < 1e-12);
    assert!((x[2] - 1.0).abs() < 1e-12);
    let diag_only = [2.0, 4.0];
    assert_eq!(thomas(&[0.0, 0.0], &diag_only, &[0.0, 0.0], &[4.0, 8.0]), vec![2.0, 2.0]);
}

#[test]
fn linear_profile_is_preserved_exactly() {
    let mut heat = Heat1D::new(21, 0.5);
    heat.set_values(|x| 2.0 * x + 1.0);
    let before = heat.u.clone();
    heat.run(0.001, 30);
    for (a, b) in heat.u.iter().zip(&before) { assert!((a - b).abs() < 1e-10, "{a} vs {b}"); }
}

#[test]
fn sine_mode_decays_at_analytic_rate() {
    let alpha = 1.0;
    let mut heat = Heat1D::new(81, alpha);
    heat.set_values(|x| (PI * x).sin());
    let t = 0.05;
    let dt = 0.001;
    heat.run(dt, (t / dt).round() as usize);
    let mid = heat.u[40];
    let expected = (-alpha * PI * PI * t).exp();
    assert!((mid - expected).abs() < 0.01, "mid {mid} expected {expected}");
    assert!(heat.max_value() < 1.0 && heat.l2_norm() > 0.0);
    let mut boundary = Heat1D::new(11, 1.0);
    boundary.set_dirichlet(5.0, -2.0);
    boundary.run(0.001, 20);
    assert_eq!(boundary.u[0], 5.0);
    assert_eq!(boundary.u[10], -2.0);
}
