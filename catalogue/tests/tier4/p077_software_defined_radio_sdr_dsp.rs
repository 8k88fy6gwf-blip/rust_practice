#[test]
fn magnitude_and_power_db() {
    assert!((magnitude(Iq { i: 3.0, q: 4.0 }) - 5.0).abs() < 1e-5);
    assert!((power_db(Iq { i: 1.0, q: 0.0 }) - 0.0).abs() < 1e-5);
    assert!((power_db(Iq { i: 0.1, q: 0.0 }) + 20.0).abs() < 1e-4);
    assert_eq!(power_db(Iq { i: 0.0, q: 0.0 }), f32::NEG_INFINITY);
}

#[test]
fn fm_demod_recovers_constant_frequency_across_wraparound() {
    let delta = 0.7f32;
    let samples: Vec<Iq> = (0..32)
        .map(|n| {
            let (q, i) = (n as f32 * delta).sin_cos();
            Iq { i, q }
        })
        .collect();
    let demod = fm_demod(&samples);
    assert_eq!(demod.len(), 31);
    for d in demod {
        assert!((d - delta).abs() < 1e-4, "expected {delta}, got {d}");
    }
}

#[test]
fn moving_average_smooths_step() {
    let smoothed = moving_average(&[0.0, 0.0, 4.0, 4.0], 2);
    assert_eq!(smoothed, vec![0.0, 0.0, 2.0, 4.0]);
    assert!(moving_average(&[1.0, 2.0], 0).is_empty());
}

#[test]
fn dft_peaks_at_tone_bin() {
    let n = 16usize;
    let target_bin = 3usize;
    let samples: Vec<Iq> = (0..n)
        .map(|t| {
            let angle = std::f32::consts::TAU * (target_bin * t) as f32 / n as f32;
            let (q, i) = angle.sin_cos();
            Iq { i, q }
        })
        .collect();
    let mags = dft_magnitudes(&samples);
    let (peak_bin, peak_val) = mags
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap();
    assert_eq!(peak_bin, target_bin);
    assert!((*peak_val - n as f32).abs() < 1e-3);
}
