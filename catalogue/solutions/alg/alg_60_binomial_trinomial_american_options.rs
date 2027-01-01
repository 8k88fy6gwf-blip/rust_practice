//! Cox-Ross-Rubinstein binomial and Boyle trinomial trees with early exercise,
//! plus a deterministic implied-volatility solver based on Black-Scholes-Merton.

fn norm_cdf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t
        - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    0.5 * (1.0 + sign * y)
}

pub fn european_bs(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, is_call: bool) -> f64 {
    if t <= 0.0 || sigma <= 0.0 {
        return if is_call {
            (s * (-q * t).exp() - k * (-r * t).exp()).max(0.0)
        } else {
            (k * (-r * t).exp() - s * (-q * t).exp()).max(0.0)
        };
    }
    let vt = sigma * t.sqrt();
    let d1 = ((s / k).ln() + (r - q + 0.5 * sigma * sigma) * t) / vt;
    let d2 = d1 - vt;
    if is_call {
        s * (-q * t).exp() * norm_cdf(d1) - k * (-r * t).exp() * norm_cdf(d2)
    } else {
        k * (-r * t).exp() * norm_cdf(-d2) - s * (-q * t).exp() * norm_cdf(-d1)
    }
}

fn crr(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool, american: bool) -> f64 {
    assert!(steps > 0);
    let dt = t / steps as f64;
    let u = (sigma * dt.sqrt()).exp();
    let d = 1.0 / u;
    let disc = (-r * dt).exp();
    let p = (((r - q) * dt).exp() - d) / (u - d);
    let _ = p;
    let growth = ((r - q) * dt).exp();
    let p = (growth - d) / (u - d);
    assert!((0.0..=1.0).contains(&p), "risk-neutral probability out of range");
    let mut values: Vec<f64> = (0..=steps)
        .map(|j| {
            let spot = s * u.powi(j as i32) * d.powi((steps - j) as i32);
            payoff(spot, k, is_call)
        })
        .collect();
    for step in (0..steps).rev() {
        for j in 0..=step {
            let hold = disc * (p * values[j + 1] + (1.0 - p) * values[j]);
            let dt_next = dt;
            let _ = dt_next;
            let spot = s * u.powi(j as i32) * d.powi((step - j) as i32);
            let cont = if american { hold.max(payoff(spot, k, is_call)) } else { hold };
            values[j] = cont;
        }
    }
    values[0]
}

fn payoff(spot: f64, k: f64, is_call: bool) -> f64 {
    if is_call { (spot - k).max(0.0) } else { (k - spot).max(0.0) }
}

pub fn crr_american(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 {
    crr(s, k, r, q, sigma, t, steps, is_call, true)
}

pub fn crr_european(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 {
    crr(s, k, r, q, sigma, t, steps, is_call, false)
}

pub fn trinomial_american(s: f64, k: f64, r: f64, q: f64, sigma: f64, t: f64, steps: usize, is_call: bool) -> f64 {
    assert!(steps > 0);
    let n = steps as i32;
    let dt = t / steps as f64;
    let h = sigma * (2.0 * dt).sqrt();
    let u = h.exp();
    let d = 1.0 / u;
    let log_drift = (r - q - 0.5 * sigma * sigma) * dt;
    let pu = 0.25 + log_drift / (2.0 * h);
    let pd = 0.25 - log_drift / (2.0 * h);
    let pm = 1.0 - pu - pd;
    assert!(pu >= 0.0 && pd >= 0.0 && pm >= 0.0);
    let disc = (-r * dt).exp();
    let width = (2 * n + 1) as usize;
    let offset = n;
    let idx = |j: i32| (j + offset) as usize;
    let mut values = vec![0.0; width];
    for j in -n..=n {
        let spot = s * u.powi(j);
        values[idx(j)] = payoff(spot, k, is_call);
    }
    for step in (0..n).rev() {
        let mut next = vec![0.0; width];
        for j in -step..=step {
            let hold = disc * (pu * values[idx(j + 1)] + pm * values[idx(j)] + pd * values[idx(j - 1)]);
            let spot = s * u.powi(j);
            next[idx(j)] = hold.max(payoff(spot, k, is_call));
        }
        for j in -(step + 1)..=(step + 1) { values[idx(j)] = next[idx(j)]; }
    }
    values[idx(0)]
}

pub fn implied_volatility(market_price: f64, s: f64, k: f64, r: f64, q: f64, t: f64, is_call: bool) -> Option<f64> {
    if market_price <= 0.0 || t <= 0.0 { return None; }
    let intrinsic = if is_call {
        (s * (-q * t).exp() - k * (-r * t).exp()).max(0.0)
    } else {
        (k * (-r * t).exp() - s * (-q * t).exp()).max(0.0)
    };
    if market_price < intrinsic - 1e-12 { return None; }
    let mut lo = 1e-6;
    let mut hi = 5.0;
    let price = |vol: f64| european_bs(s, k, r, q, vol, t, is_call);
    if price(hi) < market_price { return None; }
    for _ in 0..120 {
        let mid = 0.5 * (lo + hi);
        if price(mid) < market_price { lo = mid; } else { hi = mid; }
    }
    let v = 0.5 * (lo + hi);
    if (price(v) - market_price).abs() < 1e-6 { Some(v) } else { None }
}
