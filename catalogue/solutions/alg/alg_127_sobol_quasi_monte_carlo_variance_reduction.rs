//! 2D Sobol quasi-Monte Carlo sequence, antithetic sampling and control variates.

fn directions() -> ([u32; 32], [u32; 32]) {
    let mut v0 = [0u32; 32];
    for i in 0..32 { v0[i] = 1u32 << (31 - i); }
    let mut v1 = [0u32; 32];
    let m = [1u32, 3, 3, 9, 3, 27, 17, 63, 3, 25, 241, 33, 117, 809, 315, 135];
    for i in 0..16 {
        let mval = if i < 2 { m[i] } else if i < 8 { m[i] } else { m[i % 8] };
        v1[i] = mval << (31 - i);
    }
    // Fill remaining direction numbers via polynomial x^2+x+1 recurrence.
    let mut mvals = [0u32; 32];
    mvals[0] = 1; mvals[1] = 3;
    for i in 2..32 {
        let mk = (2u32.wrapping_mul(mvals[i - 1])) ^ (5u32.wrapping_mul(mvals[i - 2]));
        mvals[i] = mk & ((1u32 << (i + 1)) - 1).max(1);
        v1[i] = mvals[i] << (31 - i);
    }
    (v0, v1)
}

pub fn sobol_point(index: u32) -> (f64, f64) {
    static DIRS: std::sync::OnceLock<([u32; 32], [u32; 32])> = std::sync::OnceLock::new();
    let (v0, v1) = DIRS.get_or_init(directions);
    let gray = index ^ (index >> 1);
    let mut x = 0u32;
    let mut y = 0u32;
    for bit in 0..32 {
        if (gray >> bit) & 1 == 1 {
            x ^= v0[bit];
            y ^= v1[bit];
        }
    }
    (x as f64 / 4294967296.0, y as f64 / 4294967296.0)
}

pub fn sobol_sequence(n: usize) -> Vec<(f64, f64)> {
    (0..n as u32).map(sobol_point).collect()
}

pub fn sobol_integrate<F: Fn(f64, f64) -> f64>(f: F, n: usize) -> f64 {
    if n == 0 { return 0.0; }
    let mut sum = 0.0;
    for i in 1..=n as u32 {
        let (x, y) = sobol_point(i);
        sum += f(x, y);
    }
    sum / n as f64
}

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) } }
    pub fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// Returns (estimate, standard_error).
pub fn plain_mc_integrate<F: Fn(f64) -> f64>(f: F, n: usize, seed: u64) -> (f64, f64) {
    if n == 0 { return (0.0, 0.0); }
    let mut rng = Lcg::new(seed);
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    for _ in 0..n {
        let v = f(rng.next_f64());
        sum += v;
        sum_sq += v * v;
    }
    let mean = sum / n as f64;
    let var = (sum_sq / n as f64 - mean * mean).max(0.0) * n as f64 / (n.saturating_sub(1).max(1)) as f64;
    (mean, (var / n as f64).sqrt())
}

pub fn antithetic_integrate<F: Fn(f64) -> f64>(f: F, pairs: usize, seed: u64) -> (f64, f64) {
    if pairs == 0 { return (0.0, 0.0); }
    let mut rng = Lcg::new(seed);
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    for _ in 0..pairs {
        let u = rng.next_f64();
        let v = 0.5 * (f(u) + f(1.0 - u));
        sum += v;
        sum_sq += v * v;
    }
    let mean = sum / pairs as f64;
    let var = (sum_sq / pairs as f64 - mean * mean).max(0.0) * pairs as f64 / (pairs.saturating_sub(1).max(1)) as f64;
    (mean, (var / pairs as f64).sqrt())
}

pub fn control_variate_estimate(g: &[f64], h: &[f64], known_h_mean: f64) -> Option<f64> {
    if g.len() != h.len() || g.is_empty() { return None; }
    let n = g.len() as f64;
    let mg: f64 = g.iter().sum::<f64>() / n;
    let mh: f64 = h.iter().sum::<f64>() / n;
    let mut cov = 0.0;
    let mut var_h = 0.0;
    for (gi, hi) in g.iter().zip(h) {
        cov += (gi - mg) * (hi - mh);
        var_h += (hi - mh) * (hi - mh);
    }
    if var_h.abs() < 1e-15 { return Some(mg); }
    let beta = cov / var_h;
    Some(mg - beta * (mh - known_h_mean))
}
