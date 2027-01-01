fn double_integrator() -> (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let a = vec![vec![1.0, 0.1], vec![0.0, 1.0]];
    let b = vec![vec![0.005], vec![0.1]];
    let q = vec![vec![1.0, 0.0], vec![0.0, 0.1]];
    let r = vec![vec![0.01]];
    (a, b, q, r)
}

fn norm(v: &[f64]) -> f64 { v.iter().map(|x| x * x).sum::<f64>().sqrt() }

#[test]
fn lqr_stabilizes_double_integrator_and_riccati_is_symmetric() {
    let (a, b, q, r) = double_integrator();
    let (p, k) = dlqr(&a, &b, &q, &r).unwrap();
    assert_eq!(p.len(), 2);
    assert!((p[0][1] - p[1][0]).abs() < 1e-8, "P not symmetric");
    assert!(p[0][0] > 0.0 && p[1][1] > 0.0);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].len(), 2);
    let mut x = vec![1.0, 0.0];
    for _ in 0..150 {
        let u = lqr_control(&k, &x);
        let next: Vec<f64> = (0..2).map(|i| a[i][0] * x[0] + a[i][1] * x[1] + b[i][0] * u[0]).collect();
        x = next;
    }
    assert!(norm(&x) < 1e-4, "closed loop did not converge: {:?}", x);
}

#[test]
fn mpc_horizon_converges_to_lqr_and_stabilizes() {
    let (a, b, q, r) = double_integrator();
    let (_, k) = dlqr(&a, &b, &q, &r).unwrap();
    let x0 = vec![1.0, 0.0];
    let k_short = finite_horizon_gain(&a, &b, &q, &r, 1).unwrap();
    let k_long = finite_horizon_gain(&a, &b, &q, &r, 80).unwrap();
    let lqr_u = lqr_control(&k, &x0)[0];
    let short_u = lqr_control(&k_short, &x0)[0];
    let long_u = lqr_control(&k_long, &x0)[0];
    assert!((long_u - lqr_u).abs() < 1e-4, "long {long_u} lqr {lqr_u}");
    assert!((short_u - lqr_u).abs() > 1e-4);
    let traj = mpc_control(&a, &b, &q, &r, &x0, 40, 80);
    assert_eq!(traj.len(), 81);
    assert!(norm(&traj[80]) < 1e-3, "MPC final state {:?}", traj[80]);
    let first_step = traj[1][0] - (a[0][0] * x0[0] + a[0][1] * x0[1]);
    let mpc_u = first_step / b[0][0];
    assert!((mpc_u - lqr_u).abs() < 1e-3);
}

#[test]
fn constrained_mpc_respects_input_limits_and_stabilizes() {
    let (a, b, q, r) = double_integrator();
    let x0 = vec![1.0, 0.0];
    let limit = 0.5;
    let traj = mpc_control_constrained(&a, &b, &q, &r, &x0, 12, 40, limit);
    assert_eq!(traj.len(), 41);
    for w in traj.windows(2) {
        // Recover applied control from velocity increment: v_{k+1}-v_k = 0.1 u.
        let u = (w[1][1] - w[0][1]) / 0.1;
        assert!(u.abs() <= limit + 1e-9, "control {u} exceeds limit");
    }
    assert!(norm(&traj[40]) < 0.05, "constrained MPC final state {:?}", traj[40]);
}
