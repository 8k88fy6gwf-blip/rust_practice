//! ALG-35: Adaptive Runge-Kutta (RK45 / Dormand-Prince).
//!
//! Pure-`std` adaptive ODE integrator using embedded RK4 step-doubling
//! (Richardson extrapolation error estimate) over vector states `Vec<f64>`.

/// One classical 4th-order Runge-Kutta step `y(t) -> y(t + h)`.
pub fn rk4_step<F>(t: f64, y: &[f64], h: f64, f: &mut F) -> Vec<f64>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    let n = y.len();
    let k1 = f(t, y);

    let y2: Vec<f64> = (0..n).map(|i| y[i] + 0.5 * h * k1[i]).collect();
    let k2 = f(t + 0.5 * h, &y2);

    let y3: Vec<f64> = (0..n).map(|i| y[i] + 0.5 * h * k2[i]).collect();
    let k3 = f(t + 0.5 * h, &y3);

    let y4: Vec<f64> = (0..n).map(|i| y[i] + h * k3[i]).collect();
    let k4 = f(t + h, &y4);

    (0..n)
        .map(|i| y[i] + (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
        .collect()
}

/// Integrate `dy/dt = f(t, y)` from `t0` to `t_end` using adaptive step-doubling
/// RK4 control to keep local error below `tol`. Returns the final state `y(t_end)`.
pub fn integrate_adaptive<F>(
    t0: f64,
    t_end: f64,
    y0: &[f64],
    initial_h: f64,
    tol: f64,
    mut f: F,
) -> Vec<f64>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    assert!(t_end >= t0, "t_end must be >= t0");
    assert!(initial_h > 0.0 && tol > 0.0, "step and tolerance must be positive");

    let mut t = t0;
    let mut y = y0.to_vec();
    let mut h = initial_h.min(t_end - t0);

    while t < t_end {
        if t + h > t_end {
            h = t_end - t;
        }
        if h <= 1e-15 {
            break;
        }

        let y_big = rk4_step(t, &y, h, &mut f);
        let y_mid = rk4_step(t, &y, 0.5 * h, &mut f);
        let y_two = rk4_step(t + 0.5 * h, &y_mid, 0.5 * h, &mut f);

        let err = y_two
            .iter()
            .zip(y_big.iter())
            .map(|(a, b)| (a - b).abs() / 15.0)
            .fold(0.0f64, f64::max);

        if err <= tol || h <= 1e-12 {
            // Accept Richardson-extrapolated 5th-order solution.
            y = y_two
                .iter()
                .zip(y_big.iter())
                .map(|(a, b)| a + (a - b) / 15.0)
                .collect();
            t += h;
            let scale = if err == 0.0 {
                2.0
            } else {
                (0.9 * (tol / err).powf(0.2)).clamp(0.2, 4.0)
            };
            h *= scale;
        } else {
            let scale = (0.9 * (tol / err).powf(0.25)).clamp(0.1, 0.5);
            h *= scale;
        }
    }

    y
}
