#[test]
fn historical_and_parametric_var_es_coherence() {
    let returns: Vec<f64> = (0..250)
        .map(|i| {
            let x = i as f64;
            let shock = if i % 25 == 0 { -0.08 } else if i % 3 == 0 { 0.012 } else { -0.004 + 0.01 * (x.sin()) };
            shock
        })
        .collect();
    let (var, es) = historical_var_es(&returns, 0.05);
    assert!(var > 0.0);
    assert!(es >= var - 1e-12, "ES {es} < VaR {var}");
    assert!(es.is_finite());
    let (pvar, pes) = parametric_var_es(0.0, 1.0, 0.05);
    assert!((pvar - 1.6448536).abs() < 1e-3, "var {pvar}");
    assert!((pes - 2.0627128).abs() < 2e-3, "es {pes}");
    assert!(pes >= pvar);
    let (zvar, _) = parametric_var_es(0.0, 1.0, 0.025);
    assert!(zvar > pvar);
}

#[test]
fn ewma_tracks_volatility_clustering() {
    let mut returns = vec![0.002; 100];
    returns.extend(std::iter::repeat(0.04).take(100));
    returns.extend(std::iter::repeat(0.001).take(100));
    let v = ewma_variance(&returns, 0.94, None);
    let calm = v[50];
    let storm = v[190];
    let after = v[260];
    assert!(storm > calm * 10.0, "storm {storm} calm {calm}");
    assert!(after < storm * 0.5, "decay after {after} storm {storm}");
    let v2 = ewma_variance(&returns, 0.94, None);
    assert_eq!(v, v2);
}

#[test]
fn garch_fit_captures_persistence_and_forecasts_positive() {
    // Simulate a deterministic GARCH(1,1) with alpha=0.1, beta=0.8.
    let mut returns = Vec::new();
    let mut s2: f64 = 0.0004;
    let mut state = 123456789u64;
    for _ in 0..1500 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u1 = ((state >> 11) as f64 / (1u64 << 53) as f64).clamp(1e-9, 1.0 - 1e-9);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u2 = (state >> 11) as f64 / (1u64 << 53) as f64;
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        let r = s2.sqrt() * z;
        returns.push(r);
        s2 = 0.000004 + 0.1 * r * r + 0.8 * s2;
    }
    let fit = garch_fit(&returns);
    assert!(fit.omega > 0.0 && fit.alpha >= 0.0 && fit.beta >= 0.0);
    assert!(fit.persistence() > 0.7, "persistence {}", fit.persistence());
    assert!(fit.persistence() < 1.0);
    let cv = fit.conditional_variances(&returns);
    assert_eq!(cv.len(), returns.len());
    assert!(cv.iter().all(|v| *v > 0.0));
    let fc = fit.forecast(&returns, 5);
    assert_eq!(fc.len(), 5);
    assert!(fc.iter().all(|v| *v > 0.0));
    assert!((fc[4] - fit.long_run_variance()).abs() < (fc[0] - fit.long_run_variance()).abs() + 1e-12);
}
