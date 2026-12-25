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
    let _ = (x0, v0, k, m, dt, steps);
    todo!("integrate symplectic Euler forward trajectory")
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
    let _ = (x0, v0, k, m, dt, steps, target_x);
    todo!("run forward tape and backpropagate adjoints to stiffness k")
}
