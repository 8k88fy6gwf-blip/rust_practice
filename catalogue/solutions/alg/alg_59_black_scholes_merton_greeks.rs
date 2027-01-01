//! Black-Scholes-Merton European option pricing with continuous dividend yield,
//! analytic Greeks, put-call parity and high-accuracy normal CDF.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionType { Call, Put }

#[derive(Debug, Clone, Copy)]
pub struct BsmInput { pub s: f64, pub k: f64, pub r: f64, pub q: f64, pub sigma: f64, pub t: f64 }

#[derive(Debug, Clone, Copy)]
pub struct Greeks { pub delta: f64, pub gamma: f64, pub vega: f64, pub theta: f64, pub rho: f64 }

pub fn norm_pdf(x: f64) -> f64 { (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() }

/// Abramowitz & Stegun 7.1.26-based erf; absolute error < 1.5e-7.
fn erf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t
        - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    sign * y
}

pub fn norm_cdf(x: f64) -> f64 { 0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2)) }

fn d1_d2(p: &BsmInput) -> (f64, f64) {
    let vt = p.sigma * p.t.sqrt();
    let d1 = ((p.s / p.k).ln() + (p.r - p.q + 0.5 * p.sigma * p.sigma) * p.t) / vt;
    (d1, d1 - vt)
}

pub fn bsm_price(p: &BsmInput, kind: OptionType) -> f64 {
    if p.t <= 0.0 || p.sigma <= 0.0 {
        return match kind {
            OptionType::Call => (p.s * (-p.q * p.t).exp() - p.k * (-p.r * p.t).exp()).max(0.0),
            OptionType::Put => (p.k * (-p.r * p.t).exp() - p.s * (-p.q * p.t).exp()).max(0.0),
        };
    }
    let (d1, d2) = d1_d2(p);
    let dfq = (-p.q * p.t).exp();
    let dfr = (-p.r * p.t).exp();
    match kind {
        OptionType::Call => p.s * dfq * norm_cdf(d1) - p.k * dfr * norm_cdf(d2),
        OptionType::Put => p.k * dfr * norm_cdf(-d2) - p.s * dfq * norm_cdf(-d1),
    }
}

pub fn bsm_greeks(p: &BsmInput, kind: OptionType) -> Greeks {
    if p.t <= 0.0 || p.sigma <= 0.0 {
        let delta = match kind {
            OptionType::Call => if p.s > p.k { 1.0 } else { 0.0 },
            OptionType::Put => if p.s < p.k { -1.0 } else { 0.0 },
        };
        return Greeks { delta, gamma: 0.0, vega: 0.0, theta: 0.0, rho: 0.0 };
    }
    let (d1, d2) = d1_d2(p);
    let dfq = (-p.q * p.t).exp();
    let dfr = (-p.r * p.t).exp();
    let sqrt_t = p.t.sqrt();
    let pdf = norm_pdf(d1);
    let (delta, theta, rho) = match kind {
        OptionType::Call => (
            dfq * norm_cdf(d1),
            -p.s * dfq * pdf * p.sigma / (2.0 * sqrt_t) - p.r * p.k * dfr * norm_cdf(d2) + p.q * p.s * dfq * norm_cdf(d1),
            p.k * p.t * dfr * norm_cdf(d2),
        ),
        OptionType::Put => (
            dfq * (norm_cdf(d1) - 1.0),
            -p.s * dfq * pdf * p.sigma / (2.0 * sqrt_t) + p.r * p.k * dfr * norm_cdf(-d2) - p.q * p.s * dfq * norm_cdf(-d1),
            -p.k * p.t * dfr * norm_cdf(-d2),
        ),
    };
    Greeks {
        delta,
        gamma: dfq * pdf / (p.s * p.sigma * sqrt_t),
        vega: p.s * dfq * pdf * sqrt_t,
        theta,
        rho,
    }
}

pub fn put_call_parity_gap(p: &BsmInput) -> f64 {
    let call = bsm_price(p, OptionType::Call);
    let put = bsm_price(p, OptionType::Put);
    (call - put) - (p.s * (-p.q * p.t).exp() - p.k * (-p.r * p.t).exp())
}
