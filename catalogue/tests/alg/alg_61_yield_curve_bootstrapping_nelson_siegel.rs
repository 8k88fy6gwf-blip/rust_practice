#[test]
fn bootstrap_reprices_deposits_and_par_swaps() {
    let deposits = vec![(0.5, 0.03), (1.0, 0.035)];
    let swaps = vec![(2.0, 0.04), (3.0, 0.042), (5.0, 0.045)];
    let curve = bootstrap_curve(&deposits, &swaps);
    assert!(curve.len() >= 5);
    for &(t, r) in &deposits {
        assert!((zero_rate(&curve, t) - r).abs() < 1e-9);
    }
    for &(maturity, par) in &swaps {
        let val = par_swap_value(par, maturity as usize, &curve);
        assert!(val.abs() < 1e-6, "swap {maturity} value {val}");
    }
    // Discount factors strictly decreasing in maturity.
    let mut prev: f64 = 1.0;
    for &(t, _) in &curve {
        let df = discount_factor(&curve, t);
        assert!(df < prev && df > 0.0);
        prev = df;
    }
    let fwd = forward_rate(&curve, 1.0, 2.0);
    assert!(fwd > 0.0 && fwd.is_finite());
}

#[test]
fn nss_yield_curve_fit_recovers_smooth_curve() {
    let truth = Nss { b0: 0.04, b1: -0.02, b2: 0.015, b3: 0.01, l1: 1.5, l2: 5.0 };
    let times: Vec<f64> = (1..=20).map(|i| i as f64 * 0.5).collect();
    let yields: Vec<f64> = times.iter().map(|&t| truth.yield_at(t)).collect();
    let fitted = fit_nss(&times, &yields);
    let rmse = (times.iter().zip(&yields).map(|(&t, &y)| (fitted.yield_at(t) - y).powi(2)).sum::<f64>()
        / times.len() as f64).sqrt();
    assert!(rmse < 5e-4, "fit rmse {rmse}");
    assert!((fitted.yield_at(0.0) - (truth.b0 + truth.b1)).abs() < 0.01);
}
