#[test]
fn analytical_single_predict_update_step() {
    let mut kf = Kalman1D::new(0.0, 1.0);
    kf.predict(2.0, 1.0);
    assert!((kf.mean - 2.0).abs() < 1e-12);
    assert!((kf.variance - 2.0).abs() < 1e-12);

    // K = 2 / (2 + 2) = 0.5, new mean = 2 + 0.5*(4 - 2) = 3.0, new var = 1.0
    let k = kf.update(4.0, 2.0);
    assert!((k - 0.5).abs() < 1e-12);
    assert!((kf.mean - 3.0).abs() < 1e-12);
    assert!((kf.variance - 1.0).abs() < 1e-12);
}

#[test]
fn extreme_measurement_noise_limits() {
    let mut perfect = Kalman1D::new(10.0, 5.0);
    let k1 = perfect.update(42.0, 0.0);
    assert!((k1 - 1.0).abs() < 1e-12);
    assert!((perfect.mean - 42.0).abs() < 1e-12);
    assert!(perfect.variance.abs() < 1e-12);

    let mut noisy = Kalman1D::new(10.0, 5.0);
    let k2 = noisy.update(1000.0, 1e15);
    assert!(k2 < 1e-12);
    assert!((noisy.mean - 10.0).abs() < 1e-9);
}

#[test]
fn converges_to_constant_truth_under_zero_mean_noise() {
    let truth = 25.0;
    let offsets = [1.5, -1.5, 0.8, -0.8, 1.2, -1.2, 0.4, -0.4, 0.6, -0.6];
    let mut kf = Kalman1D::new(0.0, 100.0);
    let initial_var = kf.variance;

    for &off in &offsets {
        kf.predict(0.0, 0.0);
        kf.update(truth + off, 4.0);
    }
    assert!(kf.variance < initial_var / 10.0);
    assert!((kf.mean - truth).abs() < 0.2);
}

#[test]
fn tracks_linear_ramp_with_control_input() {
    let mut kf = Kalman1D::new(0.0, 1.0);
    for t in 1..=20 {
        kf.predict(1.0, 0.05);
        kf.update(t as f64 + if t % 2 == 0 { 0.3 } else { -0.3 }, 0.5);
    }
    assert!((kf.mean - 20.0).abs() < 0.3);
}
