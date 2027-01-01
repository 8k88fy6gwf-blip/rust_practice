#[test]
fn trees_converge_to_black_scholes_european() {
    let bs = european_bs(100.0, 100.0, 0.05, 0.0, 0.2, 1.0, true);
    let crr = crr_european(100.0, 100.0, 0.05, 0.0, 0.2, 1.0, 600, true);
    assert!((crr - bs).abs() < 0.02, "crr {crr} bs {bs}");
    let tri = trinomial_american(100.0, 100.0, 0.0, 0.0, 0.2, 1.0, 200, true);
    let transient_bs = european_bs(100.0, 100.0, 0.0, 0.0, 0.2, 1.0, true);
    assert!((tri - transient_bs).abs() < 0.05, "tri {tri} bs {transient_bs}");
}

#[test]
fn american_put_has_early_exercise_premium() {
    let euro = crr_european(100.0, 110.0, 0.05, 0.0, 0.3, 1.0, 400, false);
    let amer = crr_american(100.0, 110.0, 0.05, 0.0, 0.3, 1.0, 400, false);
    assert!(amer >= euro, "american {amer} < european {euro}");
    assert!(amer > euro + 0.05, "premium too small: {amer} vs {euro}");
    assert!(amer >= 10.0 - 1e-9, "below intrinsic");
    let tri_amer = trinomial_american(100.0, 110.0, 0.05, 0.0, 0.3, 1.0, 100, false);
    assert!(tri_amer >= euro - 0.05);
    assert!(tri_amer > 10.0);
}

#[test]
fn implied_volatility_recovers_input() {
    let target = 0.25;
    let price = european_bs(100.0, 100.0, 0.03, 0.01, target, 0.75, true);
    let iv = implied_volatility(price, 100.0, 100.0, 0.03, 0.01, 0.75, true).unwrap();
    assert!((iv - target).abs() < 1e-5, "iv {iv}");
    let put_price = european_bs(100.0, 100.0, 0.03, 0.01, 0.4, 0.75, false);
    let put_iv = implied_volatility(put_price, 100.0, 100.0, 0.03, 0.01, 0.75, false).unwrap();
    assert!((put_iv - 0.4).abs() < 1e-5);
    assert!(implied_volatility(0.0, 100.0, 100.0, 0.0, 0.0, 1.0, true).is_none());
}
