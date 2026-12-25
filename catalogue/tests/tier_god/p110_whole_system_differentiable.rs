#[test]
fn trajectory_length_and_initial_state() {
    let traj = simulate_spring(1.0, 0.0, 4.0, 1.0, 0.01, 100);
    assert_eq!(traj.len(), 101);
    assert_eq!(traj[0], (1.0, 0.0));
    assert!(traj[100].0 < 1.0);
}

#[test]
fn adjoint_grad_matches_central_finite_difference() {
    let (x0, v0, k, m, dt, steps, target) = (1.2, -0.3, 3.5, 1.5, 0.02, 50, 0.4);
    let (_, grad_k) = spring_loss_and_grad_k(x0, v0, k, m, dt, steps, target);
    let eps = 1e-6;
    let (lp, _) = spring_loss_and_grad_k(x0, v0, k + eps, m, dt, steps, target);
    let (lm, _) = spring_loss_and_grad_k(x0, v0, k - eps, m, dt, steps, target);
    let fd = (lp - lm) / (2.0 * eps);
    assert!((grad_k - fd).abs() < 1e-5, "adjoint={grad_k}, fd={fd}");
}

#[test]
fn gradient_descent_recovers_target_stiffness() {
    let (x0, v0, m, dt, steps) = (1.0, 0.0, 1.0, 0.02, 40);
    let true_k = 4.0;
    let target_x = simulate_spring(x0, v0, true_k, m, dt, steps)[steps].0;

    let mut k = 2.5;
    let (loss0, _) = spring_loss_and_grad_k(x0, v0, k, m, dt, steps, target_x);
    for _ in 0..80 {
        let (_, gk) = spring_loss_and_grad_k(x0, v0, k, m, dt, steps, target_x);
        k -= 1.0 * gk;
    }
    let (loss_end, _) = spring_loss_and_grad_k(x0, v0, k, m, dt, steps, target_x);
    assert!(loss_end < loss0 * 1e-3);
    assert!((k - true_k).abs() < 0.1);
}
