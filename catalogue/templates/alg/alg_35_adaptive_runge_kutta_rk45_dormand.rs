//! ALG-35: Adaptive Runge-Kutta (RK45 / Dormand-Prince).
//!
//! Pure-`std` adaptive ODE integrator using embedded RK4 step-doubling
//! (Richardson extrapolation error estimate) over vector states `Vec<f64>`.

/// One classical 4th-order Runge-Kutta step `y(t) -> y(t + h)`.
pub fn rk4_step<F>(t: f64, y: &[f64], h: f64, f: &mut F) -> Vec<f64>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    let _ = (t, y, h, f);
    todo!()
}

/// Integrate `dy/dt = f(t, y)` from `t0` to `t_end` using adaptive step-doubling
/// RK4 control to keep local error below `tol`. Returns the final state `y(t_end)`.
pub fn integrate_adaptive<F>(
    t0: f64,
    t_end: f64,
    y0: &[f64],
    initial_h: f64,
    tol: f64,
    f: F,
) -> Vec<f64>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    let _ = (t0, t_end, y0, initial_h, tol, f);
    todo!()
}
