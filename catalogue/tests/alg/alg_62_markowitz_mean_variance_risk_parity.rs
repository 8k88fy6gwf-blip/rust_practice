#[test]
fn covariance_and_min_variance_beat_equal_weight() {
    let cov = vec![vec![0.04, 0.006, 0.004], vec![0.006, 0.09, 0.01], vec![0.004, 0.01, 0.16]];
    let eq = vec![1.0 / 3.0; 3];
    let gmv_u = global_min_variance(&cov, false);
    let gmv_l = global_min_variance(&cov, true);
    assert!((gmv_u.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!((gmv_l.iter().sum::<f64>() - 1.0).abs() < 1e-8);
    for w in [&gmv_u, &gmv_l] {
        assert!(portfolio_variance(w, &cov) <= portfolio_variance(&eq, &cov) + 1e-9);
    }
    assert!(gmv_l.iter().all(|&w| w >= -1e-12));
    assert!(gmv_l[0] > gmv_l[2], "lower variance asset should get more weight");
}

#[test]
fn max_sharpe_and_sample_covariance() {
    let mean = vec![0.08, 0.14, 0.11];
    let cov = vec![vec![0.04, 0.006, 0.004], vec![0.006, 0.09, 0.01], vec![0.004, 0.01, 0.16]];
    let w = max_sharpe_weights(&mean, &cov, 0.02, false);
    assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    let eq = vec![1.0 / 3.0; 3];
    let vol = |x: &[f64]| portfolio_variance(x, &cov).sqrt();
    let ret = |x: &[f64]| x.iter().zip(&mean).map(|(a, b)| a * (b - 0.02)).sum::<f64>();
    assert!(ret(&w) / vol(&w) >= ret(&eq) / vol(&eq) - 1e-9);
    let wl = max_sharpe_weights(&mean, &cov, 0.02, true);
    assert!(wl.iter().all(|&v| v >= -1e-10));
    assert!((wl.iter().sum::<f64>() - 1.0).abs() < 1e-8);
    let returns = vec![vec![0.01, -0.02, 0.03, 0.0], vec![0.02, 0.01, -0.01, 0.02]];
    let c = sample_covariance(&returns);
    assert!((c[0][1] - c[1][0]).abs() < 1e-12);
    assert!(c[0][0] > 0.0 && c[1][1] > 0.0);
}

#[test]
fn risk_parity_equalizes_risk_contributions() {
    let cov = vec![vec![0.04, 0.006, 0.004], vec![0.006, 0.09, 0.01], vec![0.004, 0.01, 0.16]];
    let w = risk_parity_weights(&cov);
    assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(w.iter().all(|&x| x > 0.0));
    let g = marginal_risk(&w, &cov);
    let total: f64 = (0..3).map(|i| w[i] * g[i]).sum();
    for i in 0..3 {
        let rc = w[i] * g[i] / total;
        assert!((rc - 1.0 / 3.0).abs() < 1e-6, "risk contribution {i} = {rc}");
    }
}
