#[test]
fn adsr_transitions_through_all_stages() {
    let mut env = Adsr::new(
        100.0,
        AdsrParams {
            attack_s: 0.05,  // 5 samples
            decay_s: 0.05,   // 5 samples
            sustain_level: 0.5,
            release_s: 0.05, // 5 samples
        },
    );
    assert_eq!(env.stage(), EnvStage::Idle);
    assert_eq!(env.next_sample(), 0.0);

    env.note_on();
    let mut peak = 0.0f32;
    for _ in 0..5 {
        peak = peak.max(env.next_sample());
    }
    assert!((peak - 1.0).abs() < 1e-4);
    assert_eq!(env.stage(), EnvStage::Decay);

    for _ in 0..5 {
        env.next_sample();
    }
    assert_eq!(env.stage(), EnvStage::Sustain);
    assert!((env.next_sample() - 0.5).abs() < 1e-4);

    env.note_off();
    assert_eq!(env.stage(), EnvStage::Release);
    let mut last = 1.0f32;
    for _ in 0..6 {
        last = env.next_sample();
    }
    assert_eq!(last, 0.0);
    assert_eq!(env.stage(), EnvStage::Idle);
}

#[test]
fn oscillator_stays_bounded_and_render_note_fills_buffer() {
    let mut osc = Oscillator::new(48_000.0, 440.0, Waveform::Sine);
    let mut env = Adsr::new(
        48_000.0,
        AdsrParams { attack_s: 0.001, decay_s: 0.01, sustain_level: 0.8, release_s: 0.01 },
    );
    env.note_on();
    let mut buf = [0.0f32; 256];
    render_note(&mut buf, &mut osc, &mut env);
    assert!(buf.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    assert!(buf.iter().any(|&s| s.abs() > 0.5));
}

#[test]
fn square_and_saw_waveforms() {
    let mut sq = Oscillator::new(100.0, 25.0, Waveform::Square);
    assert_eq!(sq.next_sample(), 1.0);
    assert_eq!(sq.next_sample(), 1.0);
    assert_eq!(sq.next_sample(), -1.0);
    assert_eq!(sq.next_sample(), -1.0);

    let mut saw = Oscillator::new(100.0, 25.0, Waveform::Saw);
    assert!((saw.next_sample() - (-1.0)).abs() < 1e-5);
    assert!((saw.next_sample() - (-0.5)).abs() < 1e-5);
}
