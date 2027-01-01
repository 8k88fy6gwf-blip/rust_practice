//! Aberth-Ehrlich simultaneous polynomial root finding over complex numbers
//! with Cauchy root bound, Horner evaluation and derivative.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex { pub re: f64, pub im: f64 }
impl Complex {
    pub fn new(re: f64, im: f64) -> Self { Self { re, im } }
    pub fn add(self, o: Complex) -> Complex { Complex::new(self.re + o.re, self.im + o.im) }
    pub fn sub(self, o: Complex) -> Complex { Complex::new(self.re - o.re, self.im - o.im) }
    pub fn mul(self, o: Complex) -> Complex {
        Complex::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    pub fn div(self, o: Complex) -> Complex {
        let den = o.re * o.re + o.im * o.im;
        Complex::new((self.re * o.re + self.im * o.im) / den, (self.im * o.re - self.re * o.im) / den)
    }
    pub fn scale(self, s: f64) -> Complex { Complex::new(self.re * s, self.im * s) }
    pub fn inv(self) -> Complex { Complex::new(1.0, 0.0).div(self) }
    pub fn abs(self) -> f64 { (self.re * self.re + self.im * self.im).sqrt() }
    pub fn exp_i(theta: f64) -> Complex { Complex::new(theta.cos(), theta.sin()) }
}

pub fn eval_poly(coeffs: &[Complex], z: Complex) -> Complex {
    let mut acc = Complex::new(0.0, 0.0);
    for c in coeffs.iter().rev() { acc = acc.mul(z).add(*c); }
    acc
}

pub fn derivative_poly(coeffs: &[Complex]) -> Vec<Complex> {
    (1..coeffs.len()).map(|i| coeffs[i].scale(i as f64)).collect()
}

pub fn aberth_ehrlich(coeffs: &[Complex], max_iter: usize, tol: f64) -> Vec<Complex> {
    let mut c = coeffs.to_vec();
    while c.len() > 1 && c.last().unwrap().abs() < 1e-14 { c.pop(); }
    while c.len() > 1 && c.first().unwrap().abs() < 1e-14 { c.remove(0); }
    let n = c.len().saturating_sub(1);
    if n == 0 { return Vec::new(); }
    assert!((c.last().unwrap().abs()) > 1e-14, "zero leading coefficient");
    let lead = *c.last().unwrap();
    let bound = 1.0 + c[..n].iter().map(|a| a.div(lead).abs()).fold(0.0, f64::max);
    let radius = bound.max(1e-3);
    let mut roots: Vec<Complex> = (0..n)
        .map(|k| {
            let theta = 2.0 * PI * k as f64 / n as f64 + 0.4;
            Complex::new(radius * theta.cos(), radius * theta.sin())
        })
        .collect();
    let deriv = derivative_poly(&c);
    for _ in 0..max_iter {
        let mut max_step = 0.0f64;
        for k in 0..n {
            let z = roots[k];
            let p = eval_poly(&c, z);
            if p.abs() < 1e-15 { continue; }
            let dp = eval_poly(&deriv, z);
            if dp.abs() < 1e-18 { continue; }
            let w = p.div(dp);
            let mut sum = Complex::new(0.0, 0.0);
            for j in 0..n {
                if j != k {
                    let diff = z.sub(roots[j]);
                    if diff.abs() > 1e-15 { sum = sum.add(diff.inv()); }
                }
            }
            let denom = Complex::new(1.0, 0.0).sub(w.mul(sum));
            let delta = if denom.abs() < 1e-14 { w } else { w.div(denom) };
            roots[k] = z.sub(delta);
            max_step = max_step.max(delta.abs());
        }
        if max_step < tol { break; }
    }
    roots
}

pub fn find_roots(real_coeffs: &[f64]) -> Vec<Complex> {
    let c: Vec<Complex> = real_coeffs.iter().map(|&x| Complex::new(x, 0.0)).collect();
    aberth_ehrlich(&c, 500, 1e-12)
}
