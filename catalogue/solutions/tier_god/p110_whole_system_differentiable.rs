//! Project 110: Whole-System Differentiable Multiphysics & Molecular Dynamics Engine
//!
//! Pure-`std` symplectic Euler harmonic spring-mass simulation with exact
//! reverse-mode adjoint automatic differentiation through time.

/// Simulates a 1D harmonic oscillator `v' = -(k/m) x`, `x' = v` using
/// semi-implicit (symplectic) Euler integration.
/// Returns a trajectory of length `steps + 1` containing `(x_t, v_t)`.
pub fn simulate_spring(
    x0: f64,
    v0: f64,
    k: f64,
    m: f64,
    dt: f64,
    steps: usize,
) -> Vec<(f64, f64)> {
    let mut traj = Vec::with_capacity(steps + 1);
    let mut x = x0;
    let mut v = v0;
    traj.push((x, v));
    for _ in 0..steps {
        v += -(k / m) * x * dt;
        x += v * dt;
        traj.push((x, v));
    }
    traj
}

/// Computes the terminal position loss `L = 0.5 * (x_T - target_x)^2` and its
/// exact reverse-mode adjoint gradient `dL / dk` through all `steps`.
pub fn spring_loss_and_grad_k(
    x0: f64,
    v0: f64,
    k: f64,
    m: f64,
    dt: f64,
    steps: usize,
    target_x: f64,
) -> (f64, f64) {
    let traj = simulate_spring(x0, v0, k, m, dt, steps);
    let (x_final, _) = traj[steps];
    let diff = x_final - target_x;
    let loss = 0.5 * diff * diff;

    // Reverse-mode adjoint variables for (x_t, v_t).
    let mut adj_x = diff;
    let mut adj_v = 0.0f64;
    let mut adj_k = 0.0f64;

    for t in (0..steps).rev() {
        let (x_t, _) = traj[t];
        // x_{t+1} = x_t + v_{t+1} * dt
        adj_v += adj_x * dt;
        // v_{t+1} = v_t - (k / m) * x_t * dt
        adj_k += adj_v * (-x_t * dt / m);
        adj_x += adj_v * (-k * dt / m);
    }
    (loss, adj_k)
}
