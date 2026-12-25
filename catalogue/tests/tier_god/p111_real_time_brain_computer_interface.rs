#[test]
fn car_removes_common_mode_noise_and_zero_means() {
    let frame = [100.0, 102.0, 98.0, 104.0];
    let out = common_average_reference(&frame);
    assert!(out.iter().sum::<f64>().abs() < 1e-12);
    assert!((out[0] - (-1.0)).abs() < 1e-12);
    assert!((out[3] - 3.0).abs() < 1e-12);
}

#[test]
fn bandpass_attenuates_dc_and_passes_midband() {
    let fs = 2000.0;
    let mut f_dc = BandpassChannel::new(fs, 100.0, 600.0);
    let mut last_dc = 0.0;
    for _ in 0..400 {
        last_dc = f_dc.process(10.0);
    }
    assert!(last_dc.abs() < 0.05);

    let mut f_sig = BandpassChannel::new(fs, 100.0, 600.0);
    let mut peak = 0.0f64;
    for i in 0..400 {
        let t = i as f64 / fs;
        let s = (2.0 * std::f64::consts::PI * 250.0 * t).sin();
        let y = f_sig.process(s);
        if i > 100 {
            peak = peak.max(y.abs());
        }
    }
    assert!(peak > 0.4);
}

#[test]
fn detect_spikes_enforces_refractory_period() {
    let sig = [0.0, 0.2, 5.0, 4.5, 0.1, 0.0, -6.0, 0.0, 5.5];
    assert_eq!(detect_spikes(&sig, 3.0, 2), vec![2, 6]);
}
