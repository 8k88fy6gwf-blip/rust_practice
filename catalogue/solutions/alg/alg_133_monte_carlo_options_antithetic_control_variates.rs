//! Monte Carlo European option pricing with antithetic variates and a
//! stock-price control variate.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    pub fn next_f64(&mut self) -> f64 { (self.next_u64() as f64) / ((1u64 << 53) as f64) }
    pub fn normal(&mut self) -> f64 {
        let u1 = self.next_f64().clamp(1e-12, 1.0 - 1e-12);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn norm_cdf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t
        - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    0.5 * (1.0 + sign * y)
}

pub fn black_scholes_call(s: f64, k: f64, r: f64, sigma: f64, t: f64) -> f64 {
    if t <= 0.0 || sigma <= 0.0 { return (s - k * (-r * t).exp()).max(0.0); }
    let vt = sigma * t.sqrt();
    let d1 = ((s / k).ln() + (r + 0.5 * sigma * sigma) * t) / vt;
    let d2 = d1 - vt;
    s * norm_cdf(d1) - k * (-r * t).exp() * norm_cdf(d2)
}

fn terminal(s: f64, r: f64, sigma: f64, t: f64, z: f64) -> f64 {
    s * ((r - 0.5 * sigma * sigma) * t + sigma * t.sqrt() * z).exp()
}

fn mean_se(values: &[f64]) -> (f64, f64) {
    if values.is_empty() { return (0.0, 0.0); }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = if values.len() > 1 {
        values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)
    } else { 0.0 };
    (mean, (var / n).sqrt())
}

pub fn mc_call(s: f64, k: f64, r: f64, sigma: f64, t: f64, paths: usize, seed: u64) -> (f64, f64) {
    if sigma <= 0.0 { return ((s - k * (-r * t).exp()).max(0.0), 0.0); }
    let mut rng = Lcg::new(seed);
    let disc = (-r * t).exp();
    let payoffs: Vec<f64> = (0..paths).map(|_| {
        let st = terminal(s, r, sigma, t, rng.normal());
        disc * (st - k).max(0.0)
    }).collect();
    mean_se(&payoffs)
}

pub fn mc_call_antithetic(s: f64, k: f64, r: f64, sigma: f64, t: f64, pairs: usize, seed: u64) -> (f64, f64) {
    if sigma <= 0.0 { return ((s - k * (-r * t).exp()).max(0.0), 0.0); }
    let mut rng = Lcg::new(seed);
    let disc = (-r * t).exp();
    let mut pair_means = Vec::with_capacity(pairs);
    for _ in 0..pairs {
        let z = rng.normal();
        let up = (terminal(s, r, sigma, t, z) - k).max(0.0);
        let down = (terminal(s, r, sigma, t, -z) - k).max(0.0);
        pair_means.push(disc * 0.5 * (up + down));
    }
    mean_se(&pair_means)
}

pub fn mc_call_control_variate(s: f64, k: f64, r: f64, sigma: f64, t: f64, paths: usize, seed: u64) -> (f64, f64) {
    if sigma <= 0.0 { return ((s - k * (-r * t).exp()).max(0.0), 0.0); }
    let mut rng = Lcg::new(seed);
    let disc = (-r * t).exp();
    let mut ys = Vec::with_capacity(paths);
    let mut xs = Vec::with_capacity(paths);
    for _ in 0..paths {
        let st = terminal(s, r, sigma, t, rng.normal());
        ys.push(disc * (st - k).max(0.0));
        xs.push(st);
    }
    let n = paths as f64;
    if paths < 2 { return mean_se(&ys); }
    let my = ys.iter().sum::<f64>() / n;
    let mx = xs.iter().sum::<f64>() / n;
    let mut cov = 0.0;
    let mut var_x = 0.0;
    for (y, x) in ys.iter().zip(&xs) {
        cov += (y - my) * (x - mx);
        var_x += (x - mx) * (x - mx);
    }
    let beta = if var_x > 1e-18 { cov / var_x } else { 0.0 };
    let known_x = s * (r * t).exp();
    let adjusted: Vec<f64> = ys.iter().zip(&xs).map(|(y, x)| y - beta * (x - known_x)).collect();
    mean_se(&adjusted)
}
