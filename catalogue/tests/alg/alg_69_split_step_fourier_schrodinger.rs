use std::f64::consts::PI;

#[test]
fn fft_matches_dft_and_round_trips() {
    let mut a = vec![Complex::new(1.0, 0.0), Complex::new(2.0, 0.0), Complex::new(3.0, 0.0), Complex::new(4.0, 0.0)];
    let orig = a.clone();
    fft(&mut a, false);
    assert!((a[0].re - 10.0).abs() < 1e-10 && a[0].im.abs() < 1e-10);
    assert!((a[1].re + 2.0).abs() < 1e-10 && (a[1].im - 2.0).abs() < 1e-10);
    assert!((a[2].re + 2.0).abs() < 1e-10 && a[2].im.abs() < 1e-10);
    assert!((a[3].re + 2.0).abs() < 1e-10 && (a[3].im + 2.0).abs() < 1e-10);
    fft(&mut a, true);
    for (x, y) in a.iter().zip(&orig) {
        assert!((x.re - y.re).abs() < 1e-10 && (x.im - y.im).abs() < 1e-10);
    }
    let p_in: f64 = orig.iter().map(|c| c.abs2()).sum();
    let mut b = orig.clone();
    fft(&mut b, false);
    let p_out: f64 = b.iter().map(|c| c.abs2()).sum::<f64>() / 4.0;
    assert!((p_in - p_out).abs() < 1e-9);
}

#[test]
fn free_gaussian_wavepacket_spreads_analytically() {
    let n = 512usize;
    let dx = 0.05f64;
    let sigma = 1.0f64;
    let k0 = 1.0f64;
    let mut psi = vec![Complex::default(); n];
    let amp = (2.0 * PI * sigma * sigma).powf(-0.25);
    for j in 0..n {
        let x = (j as f64 - n as f64 / 2.0) * dx;
        let envelope = amp * (-(x * x) / (4.0 * sigma * sigma)).exp();
        psi[j] = Complex::from_polar(envelope, k0 * x);
    }
    let norm_before: f64 = psi.iter().map(|c| c.abs2()).sum::<f64>() * dx;
    for c in &mut psi { *c = c.scale(1.0 / norm_before.sqrt()); }
    let v = vec![0.0; n];
    let t_total = 1.2f64;
    let steps = 120usize;
    let dt = t_total / steps as f64;
    let var0 = expected_position_variance(&psi, dx);
    assert!((var0 - sigma * sigma).abs() < 0.05, "var0 {var0}");
    propagate(&mut psi, &v, dt, steps, dx);
    let norm_after: f64 = psi.iter().map(|c| c.abs2()).sum::<f64>() * dx;
    assert!((norm_after - 1.0).abs() < 1e-6, "norm {norm_after}");
    let pos = expected_position(&psi, dx);
    assert!((pos - k0 * t_total).abs() < 0.15, "position {pos}");
    let expected_var = sigma * sigma + t_total * t_total / (4.0 * sigma * sigma);
    let var = expected_position_variance(&psi, dx);
    assert!((var - expected_var).abs() / expected_var < 0.12, "var {var} expected {expected_var}");
}

#[test]
fn constant_potential_adds_global_phase_and_conserves_norm() {
    let n = 128usize;
    let dx = 0.1f64;
    let init: Vec<Complex> = (0..n)
        .map(|j| Complex::from_polar((-(j as f64 - 64.0).powi(2) / 50.0).exp(), 0.0))
        .collect();
    let mut free = init.clone();
    let mut shifted = init.clone();
    let zero = vec![0.0; n];
    let v = vec![2.0; n];
    let dt = 0.01;
    let steps = 20;
    propagate(&mut free, &zero, dt, steps, dx);
    propagate(&mut shifted, &v, dt, steps, dx);
    let norm: f64 = shifted.iter().map(|c| c.abs2()).sum();
    let norm0: f64 = init.iter().map(|c| c.abs2()).sum();
    assert!((norm - norm0).abs() / norm0 < 1e-12);
    let theta = -2.0 * dt * steps as f64;
    let phase = Complex::exp_i(theta);
    for (a, b) in free.iter().zip(&shifted) {
        assert!((a.abs2() - b.abs2()).abs() < 1e-12);
        assert!((b.re - phase.mul(*a).re).abs() < 1e-10);
        assert!((b.im - phase.mul(*a).im).abs() < 1e-10);
    }
}
