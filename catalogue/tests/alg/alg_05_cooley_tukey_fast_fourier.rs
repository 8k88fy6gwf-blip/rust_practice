#[test]
fn rejects_non_power_of_two() {
    let bad = vec![Complex::ZERO; 6];
    assert_eq!(fft(&bad), Err(FftError::NotPowerOfTwo(6)));
    assert_eq!(ifft(&bad), Err(FftError::NotPowerOfTwo(6)));
}

#[test]
fn impulse_response_is_flat_spectrum() {
    let mut sig = vec![Complex::ZERO; 8];
    sig[0] = Complex::new(1.0, 0.0);
    let spec = fft(&sig).unwrap();
    for c in spec {
        assert!((c.re - 1.0).abs() < 1e-10);
        assert!(c.im.abs() < 1e-10);
    }
}

#[test]
fn pure_tone_peak_and_parseval() {
    let n = 64;
    let freq = 5.0;
    let sig: Vec<Complex> = (0..n)
        .map(|i| {
            let theta = 2.0 * std::f64::consts::PI * freq * (i as f64) / (n as f64);
            Complex::new(theta.cos(), 0.0)
        })
        .collect();
    let spec = fft(&sig).unwrap();
    // Peak at bins 5 and 59 with magnitude N/2 = 32.
    assert!((spec[5].norm_sq().sqrt() - 32.0).abs() < 1e-8);
    assert!((spec[n - 5].norm_sq().sqrt() - 32.0).abs() < 1e-8);

    let time_energy: f64 = sig.iter().map(|c| c.norm_sq()).sum();
    let freq_energy: f64 = spec.iter().map(|c| c.norm_sq()).sum::<f64>() / (n as f64);
    assert!((time_energy - freq_energy).abs() < 1e-8);
}

#[test]
fn matches_naive_dft_and_round_trips() {
    let sig = vec![
        Complex::new(1.0, 0.5),
        Complex::new(-2.0, 1.0),
        Complex::new(0.25, -0.75),
        Complex::new(3.0, 0.0),
        Complex::new(-1.0, -1.0),
        Complex::new(0.5, 2.0),
        Complex::new(1.5, -0.25),
        Complex::new(-0.5, 0.75),
    ];
    let n = sig.len();
    let fast = fft(&sig).unwrap();
    for (k, f) in fast.iter().enumerate() {
        let mut sum = Complex::ZERO;
        for (t, x) in sig.iter().enumerate() {
            let angle = -2.0 * std::f64::consts::PI * (k * t) as f64 / (n as f64);
            sum = sum.add(x.mul(Complex::new(angle.cos(), angle.sin())));
        }
        assert!((f.re - sum.re).abs() < 1e-9 && (f.im - sum.im).abs() < 1e-9);
    }

    let recovered = ifft(&fast).unwrap();
    for (a, b) in sig.iter().zip(recovered.iter()) {
        assert!((a.re - b.re).abs() < 1e-10 && (a.im - b.im).abs() < 1e-10);
    }
}
