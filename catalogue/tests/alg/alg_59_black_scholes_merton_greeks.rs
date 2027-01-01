use std::f64::consts::PI;
fn base() -> BsmInput { BsmInput { s: 100.0, k: 100.0, r: 0.05, q: 0.0, sigma: 0.2, t: 1.0 } }

#[test]
fn known_reference_prices_and_parity() {
    let p = base();
    let call = bsm_price(&p, OptionType::Call);
    let put = bsm_price(&p, OptionType::Put);
    assert!((call - 10.45058357).abs() < 1e-4, "call {call}");
    assert!((put - 5.57352602).abs() < 1e-4, "put {put}");
    assert!(put_call_parity_gap(&p).abs() < 1e-10);
    let div = BsmInput { q: 0.03, ..p };
    assert!(put_call_parity_gap(&div).abs() < 1e-10);
}

#[test]
fn normal_distribution_known_values() {
    assert!((norm_cdf(0.0) - 0.5).abs() < 1e-7);
    assert!((norm_cdf(1.96) - 0.9750021).abs() < 1e-4);
    assert!((norm_pdf(0.0) - 1.0 / (2.0 * PI).sqrt()).abs() < 1e-12);
    assert!((norm_cdf(-1.0) + norm_cdf(1.0) - 1.0).abs() < 1e-7);
}

#[test]
fn greeks_match_finite_differences() {
    let p = base();
    let g = bsm_greeks(&p, OptionType::Call);
    let h = 1e-4;
    let up = BsmInput { s: p.s + h, ..p };
    let down = BsmInput { s: p.s - h, ..p };
    let fd_delta = (bsm_price(&up, OptionType::Call) - bsm_price(&down, OptionType::Call)) / (2.0 * h);
    assert!((g.delta - fd_delta).abs() < 1e-3, "delta {} vs {}", g.delta, fd_delta);
    let vol_up = BsmInput { sigma: p.sigma + h, ..p };
    let fd_vega = (bsm_price(&vol_up, OptionType::Call) - bsm_price(&p, OptionType::Call)) / h;
    assert!((g.vega - fd_vega).abs() < 5e-2, "vega {} vs {}", g.vega, fd_vega);
    let t_up = BsmInput { t: p.t + h, ..p };
    let fd_theta = -(bsm_price(&t_up, OptionType::Call) - bsm_price(&p, OptionType::Call)) / h;
    assert!((g.theta - fd_theta).abs() < 5e-2, "theta {} vs {}", g.theta, fd_theta);
    assert!(g.gamma > 0.0 && g.delta > 0.0 && g.delta < 1.0);
    let put = bsm_greeks(&p, OptionType::Put);
    assert!((put.delta - (g.delta - 1.0)).abs() < 1e-10);
}

#[test]
fn expiry_and_zero_volatility_edge_cases() {
    let p = BsmInput { t: 0.0, ..base() };
    assert!((bsm_price(&p, OptionType::Call) - 0.0).abs() < 1e-12);
    let itm = BsmInput { s: 120.0, ..p };
    assert!((bsm_price(&itm, OptionType::Call) - 20.0).abs() < 1e-12);
    assert!((bsm_price(&itm, OptionType::Put) - 0.0).abs() < 1e-12);
    let z = BsmInput { sigma: 0.0, s: 110.0, ..base() };
    assert!((bsm_price(&z, OptionType::Call) - 110.0 + 100.0 * (-0.05f64).exp()).abs() < 1e-10);
}
