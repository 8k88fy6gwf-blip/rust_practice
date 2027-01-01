use super::*;

#[test]
fn plain_monte_carlo_tracks_black_scholes() {
    let bs = black_scholes_call(100.0, 100.0, 0.05, 0.2, 1.0);
    assert!((bs - 10.45058357).abs() < 1e-4);
    let (est, se) = mc_call(100.0, 100.0, 0.05, 0.2, 1.0, 40_000, 7);
    assert!((est - bs).abs() < 0.35, "mc {est} bs {bs} se {se}");
    assert!(se > 0.0 && se < 0.2);
    let (again, se2) = mc_call(100.0, 100.0, 0.05, 0.2, 1.0, 40_000, 7);
    assert_eq!((est, se), (again, se2));
}

#[test]
fn antithetic_and_control_variates_reduce_standard_error() {
    let bs = black_scholes_call(100.0, 100.0, 0.05, 0.2, 1.0);
    let (plain, se_plain) = mc_call(100.0, 100.0, 0.05, 0.2, 1.0, 20_000, 11);
    let (anti, se_anti) = mc_call_antithetic(100.0, 100.0, 0.05, 0.2, 1.0, 10_000, 11);
    let (ctrl, se_ctrl) = mc_call_control_variate(100.0, 100.0, 0.05, 0.2, 1.0, 20_000, 11);
    assert!(se_anti < se_plain, "antithetic se {se_anti} vs {se_plain}");
    assert!(se_ctrl < se_plain, "control se {se_ctrl} vs {se_plain}");
    assert!((anti - bs).abs() < 0.4, "anti {anti}");
    assert!((ctrl - bs).abs() < 0.4, "ctrl {ctrl}");
    let _ = plain;
}

#[test]
fn zero_volatility_and_small_sample_edges() {
    let (v, se) = mc_call(110.0, 100.0, 0.05, 0.0, 1.0, 100, 1);
    assert_eq!(se, 0.0);
    assert!((v - (110.0 - 100.0 * (-0.05f64).exp())).abs() < 1e-9);
    let (v2, se2) = mc_call_antithetic(90.0, 100.0, 0.0, 0.0, 1.0, 10, 1);
    assert_eq!(v2, 0.0);
    assert_eq!(se2, 0.0);
    let (c, sc) = mc_call_control_variate(100.0, 100.0, 0.05, 0.2, 1.0, 1, 3);
    assert!(c.is_finite() && sc == 0.0);
}
