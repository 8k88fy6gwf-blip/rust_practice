//! Yield-curve bootstrapping from deposits and par swaps with log-linear
//! discount interpolation, forward rates, and Nelson-Siegel-Svensson fitting.

pub fn discount_factor(curve: &[(f64, f64)], t: f64) -> f64 {
    assert!(!curve.is_empty() && t >= 0.0);
    if t <= curve[0].0 {
        return (-curve[0].1 * t).exp();
    }
    let last = curve[curve.len() - 1];
    if t >= last.0 { return (-last.1 * t).exp(); }
    for w in curve.windows(2) {
        let (t0, r0) = w[0];
        let (t1, r1) = w[1];
        if t >= t0 && t <= t1 {
            let y0 = -r0 * t0;
            let y1 = -r1 * t1;
            let ln_df = y0 + (y1 - y0) * (t - t0) / (t1 - t0);
            return ln_df.exp();
        }
    }
    (-last.1 * t).exp()
}

pub fn zero_rate(curve: &[(f64, f64)], t: f64) -> f64 {
    if t <= 0.0 { return curve[0].1; }
    -discount_factor(curve, t).ln() / t
}

pub fn forward_rate(curve: &[(f64, f64)], t1: f64, t2: f64) -> f64 {
    assert!(t2 > t1 && t1 >= 0.0);
    let d1 = discount_factor(curve, t1);
    let d2 = discount_factor(curve, t2);
    (d1 / d2).ln() / (t2 - t1)
}

pub fn bootstrap_curve(deposits: &[(f64, f64)], swaps: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut curve: Vec<(f64, f64)> = deposits.to_vec();
    curve.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut swaps_sorted = swaps.to_vec();
    swaps_sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for (maturity, par_rate) in swaps_sorted {
        let n = maturity.round() as usize;
        assert!(n >= 1 && (n as f64 - maturity).abs() < 1e-9);
        // Pin intermediate annual coupon dates to the current curve so that
        // adding pillar T does not alter earlier cash-flow discount factors.
        for k in 1..n {
            let tk = k as f64;
            if curve.iter().all(|(t, _)| (*t - tk).abs() > 1e-9) {
                let r = zero_rate(&curve, tk);
                curve.push((tk, r));
                curve.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            }
        }
        let mut prev_annuity = 0.0;
        for k in 1..n {
            prev_annuity += discount_factor(&curve, k as f64);
        }
        let df_t = (1.0 - par_rate * prev_annuity) / (1.0 + par_rate);
        assert!(df_t > 0.0, "non-positive discount factor at maturity {maturity}");
        let r = -df_t.ln() / maturity;
        curve.retain(|(t, _)| (*t - maturity).abs() > 1e-9);
        curve.push((maturity, r));
        curve.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    }
    curve
}

pub fn par_swap_value(par_rate: f64, maturity_years: usize, curve: &[(f64, f64)]) -> f64 {
    let mut value = -1.0;
    for k in 1..=maturity_years {
        value += par_rate * discount_factor(curve, k as f64);
    }
    value += discount_factor(curve, maturity_years as f64);
    value
}

#[derive(Debug, Clone, Copy)]
pub struct Nss {
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub b3: f64,
    pub l1: f64,
    pub l2: f64,
}

fn ns_shape(x: f64) -> (f64, f64) {
    if x.abs() < 1e-10 { return (1.0, 0.0); }
    let e = (-x).exp();
    let f1 = (1.0 - e) / x;
    (f1, f1 - e)
}

impl Nss {
    pub fn yield_at(&self, t: f64) -> f64 {
        if t <= 0.0 { return self.b0 + self.b1; }
        let (f1, f2) = ns_shape(t / self.l1);
        let (_g1, g2) = ns_shape(t / self.l2);
        self.b0 + self.b1 * f1 + self.b2 * f2 + self.b3 * g2
    }
}

fn sse(p: &[f64; 6], times: &[f64], yields: &[f64]) -> f64 {
    let m = Nss { b0: p[0], b1: p[1], b2: p[2], b3: p[3], l1: p[4].max(0.05), l2: p[5].max(0.05) };
    times.iter().zip(yields).map(|(&t, &y)| (m.yield_at(t) - y).powi(2)).sum()
}

pub fn fit_nss(times: &[f64], yields: &[f64]) -> Nss {
    assert_eq!(times.len(), yields.len());
    assert!(!times.is_empty());
    let mean = yields.iter().sum::<f64>() / yields.len() as f64;
    let mut p = [mean, yields[0] - mean, 0.0, 0.0, 1.5, 4.0];
    let mut steps = [0.2, 0.2, 0.2, 0.2, 0.5, 1.0];
    let mut best = sse(&p, times, yields);
    for _ in 0..250 {
        let mut improved = false;
        for i in 0..6 {
            if steps[i] < 1e-9 { continue; }
            for dir in [-1.0, 1.0] {
                let mut q = p;
                q[i] += dir * steps[i];
                if (i == 4 || i == 5) && q[i] < 0.05 { continue; }
                let s = sse(&q, times, yields);
                if s + 1e-18 < best {
                    best = s;
                    p = q;
                    improved = true;
                }
            }
        }
        if !improved {
            for s in &mut steps { *s *= 0.6; }
            if steps.iter().all(|&s| s < 1e-8) { break; }
        }
    }
    Nss { b0: p[0], b1: p[1], b2: p[2], b3: p[3], l1: p[4], l2: p[5] }
}
