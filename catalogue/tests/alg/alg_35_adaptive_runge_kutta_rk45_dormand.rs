#[test]
fn integrates_exponential_growth_accurately() {
    // dy/dt = y, y(0) = 1 => y(2) = e^2
    let y = integrate_adaptive(0.0, 2.0, &[1.0], 0.5, 1e-9, |_t, state| vec![state[0]]);
    assert!((y[0] - 2.0f64.exp()).abs() < 1e-7, "got {}", y[0]);
}

#[test]
fn integrates_harmonic_oscillator_preserving_position_and_energy() {
    // x' = v, v' = -x, x(0) = 1, v(0) = 0 => x(t) = cos(t), v(t) = -sin(t)
    let t_end = std::f64::consts::TAU;
    let y = integrate_adaptive(0.0, t_end, &[1.0, 0.0], 0.4, 1e-9, |_t, s| vec![s[1], -s[0]]);
    assert!((y[0] - 1.0).abs() < 1e-6, "x={}", y[0]);
    assert!(y[1].abs() < 1e-6, "v={}", y[1]);
    let energy = 0.5 * (y[0] * y[0] + y[1] * y[1]);
    assert!((energy - 0.5).abs() < 1e-6);
}

#[test]
fn zero_interval_returns_initial_state() {
    let y = integrate_adaptive(3.0, 3.0, &[2.0, -5.0], 0.1, 1e-8, |_t, s| s.to_vec());
    assert_eq!(y, vec![2.0, -5.0]);
}
