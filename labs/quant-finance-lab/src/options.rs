//! Option pricing lab: Black-Scholes-Merton calls/puts and CRR American puts.

fn erf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t
        - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    sign * y
}

pub fn norm_cdf(x: f64) -> f64 { 0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2)) }

pub fn bsm_call(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64) -> f64 {
    if t <= 0.0 || sigma <= 0.0 { return (s * (-q * t).exp() - k * (-r * t).exp()).max(0.0); }
    let vt = sigma * t.sqrt();
    let d1 = ((s / k).ln() + (r - q + 0.5 * sigma * sigma) * t) / vt;
    let d2 = d1 - vt;
    s * (-q * t).exp() * norm_cdf(d1) - k * (-r * t).exp() * norm_cdf(d2)
}

pub fn bsm_put(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64) -> f64 {
    bsm_call(s, k, r, q, sigma, t) - (s * (-q * t).exp() - k * (-r * t).exp())
}

pub fn crr_american_put(s: f64, k: f64, r: f64, sigma: f64, t: f64, steps: usize) -> f64 {
    assert!(steps > 0);
    let dt = t / steps as f64;
    let u = (sigma * dt.sqrt()).exp();
    let d = 1.0 / u;
    let disc = (-r * dt).exp();
    let p = ((r * dt).exp() - d) / (u - d);
    let mut values: Vec<f64> = (0..=steps).map(|j| {
        let spot = s * u.powi(j as i32) * d.powi((steps - j) as i32);
        (k - spot).max(0.0)
    }).collect();
    for step in (0..steps).rev() {
        for j in 0..=step {
            let hold = disc * (p * values[j + 1] + (1.0 - p) * values[j]);
            let spot = s * u.powi(j as i32) * d.powi((step - j) as i32);
            values[j] = hold.max(k - spot);
        }
    }
    values[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_call_and_parity() {
        let call = bsm_call(100.0, 100.0, 0.05, 0.0, 0.2, 1.0);
        let put = bsm_put(100.0, 100.0, 0.05, 0.0, 0.2, 1.0);
        assert!((call - 10.45058357).abs() < 1e-4);
        assert!((call - put - (100.0 - 100.0 * (-0.05f64).exp())).abs() < 1e-9);
    }

    #[test]
    fn american_put_has_early_exercise_premium() {
        let euro = bsm_put(100.0, 110.0, 0.05, 0.0, 0.3, 1.0);
        let amer = crr_american_put(100.0, 110.0, 0.05, 0.3, 1.0, 300);
        assert!(amer >= euro);
        assert!(amer > 10.0);
    }
}
