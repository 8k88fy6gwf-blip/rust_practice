use std::f64::consts::PI;

#[test]
fn yin_detects_sine_pitch_with_harmonics_and_rejects_silence() {
    let sr = 8000.0;
    let sig = sine_wave(440.0, sr, 2048);
    let f = yin_pitch_detection(&sig, sr, 0.15, 80.0, 1000.0).unwrap();
    assert!((f - 440.0).abs() / 440.0 < 0.02, "detected {f}");
    let harmonics: Vec<f64> = (0..2048).map(|i| {
        let t = i as f64 / sr;
        (2.0 * PI * 220.0 * t).sin() + 0.5 * (2.0 * PI * 440.0 * t).sin()
    }).collect();
    let f2 = yin_pitch_detection(&harmonics, sr, 0.2, 80.0, 1000.0).unwrap();
    assert!((f2 - 220.0).abs() / 220.0 < 0.03, "detected harmonic pitch {f2}");
    assert!(yin_pitch_detection(&vec![0.0; 2048], sr, 0.15, 80.0, 1000.0).is_none());
    let short = vec![0.0; 10];
    assert!(yin_pitch_detection(&short, sr, 0.15, 80.0, 1000.0).is_none());
}

#[test]
fn phase_vocoder_stretches_length_and_preserves_pitch() {
    let sr = 8000.0;
    let sig = sine_wave(440.0, sr, 6144);
    let stretched = phase_vocoder_time_stretch(&sig, 2.0);
    assert!((stretched.len() as f64 - sig.len() as f64 * 2.0).abs() <= 2.0, "len {}", stretched.len());
    let peak = stretched.iter().fold(0.0f64, |a, &b| a.max(b.abs()));
    assert!(peak > 0.5 && peak < 1.5, "peak {peak}");
    let pitch = yin_pitch_detection(&stretched, sr, 0.15, 80.0, 1000.0).unwrap();
    assert!((pitch - 440.0).abs() / 440.0 < 0.04, "pitch after stretch {pitch}");
}

#[test]
fn compression_and_sine_helper_edge_cases() {
    let sr = 4000.0;
    let sig = sine_wave(300.0, sr, 4096);
    let compressed = phase_vocoder_time_stretch(&sig, 0.5);
    assert!((compressed.len() as f64 - 2048.0).abs() <= 2.0);
    let pitch = yin_pitch_detection(&compressed, sr, 0.2, 100.0, 800.0).unwrap();
    assert!((pitch - 300.0).abs() / 300.0 < 0.05, "pitch after compression {pitch}");
    let tail = sine_wave(440.0, sr, 10);
    assert!(tail.iter().all(|x| x.is_finite()));
    assert!((tail[0]).abs() < 1e-12);
    let _ = PI;
}
