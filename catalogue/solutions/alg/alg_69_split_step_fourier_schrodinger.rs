//! Radix-2 FFT and split-step Fourier propagation of the 1D time-dependent
//! Schrödinger equation H = -1/2 d^2/dx^2 + V(x) (units ħ = m = 1).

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
    pub fn scale(self, s: f64) -> Complex { Complex::new(self.re * s, self.im * s) }
    pub fn abs2(self) -> f64 { self.re * self.re + self.im * self.im }
    pub fn from_polar(r: f64, theta: f64) -> Complex { Complex::new(r * theta.cos(), r * theta.sin()) }
    pub fn exp_i(theta: f64) -> Complex { Complex::new(theta.cos(), theta.sin()) }
}

pub fn fft(a: &mut [Complex], inverse: bool) {
    let n = a.len();
    assert!(n.is_power_of_two(), "FFT length must be a power of two");
    if n <= 1 { return; }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { a.swap(i, j); }
    }
    let mut len = 2usize;
    while len <= n {
        let angle = 2.0 * PI / len as f64 * if inverse { 1.0 } else { -1.0 };
        let wlen = Complex::exp_i(angle);
        for start in (0..n).step_by(len) {
            let mut w = Complex::new(1.0, 0.0);
            for k in 0..len / 2 {
                let u = a[start + k];
                let v = a[start + k + len / 2].mul(w);
                a[start + k] = u.add(v);
                a[start + k + len / 2] = u.sub(v);
                w = w.mul(wlen);
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv = 1.0 / n as f64;
        for x in a.iter_mut() { *x = x.scale(inv); }
    }
}

pub fn step(psi: &mut [Complex], potential: &[f64], dt: f64, dx: f64) {
    let n = psi.len();
    assert!(n.is_power_of_two() && potential.len() == n);
    for j in 0..n {
        let phase = -0.5 * potential[j] * dt;
        psi[j] = psi[j].mul(Complex::exp_i(phase));
    }
    fft(psi, false);
    for j in 0..n {
        let m = if j < n / 2 { j as i64 } else { j as i64 - n as i64 };
        let k = 2.0 * PI * m as f64 / (n as f64 * dx);
        let phase = -0.5 * k * k * dt;
        psi[j] = psi[j].mul(Complex::exp_i(phase));
    }
    fft(psi, true);
    for j in 0..n {
        let phase = -0.5 * potential[j] * dt;
        psi[j] = psi[j].mul(Complex::exp_i(phase));
    }
}

pub fn propagate(psi: &mut [Complex], potential: &[f64], dt: f64, steps: usize, dx: f64) {
    for _ in 0..steps { step(psi, potential, dt, dx); }
}

pub fn prob_norm(psi: &[Complex]) -> f64 { psi.iter().map(|c| c.abs2()).sum() }

pub fn expected_position(psi: &[Complex], dx: f64) -> f64 {
    let n = psi.len();
    let mut s = 0.0;
    for (j, c) in psi.iter().enumerate() {
        let x = (j as f64 - n as f64 / 2.0) * dx;
        s += x * c.abs2();
    }
    s * dx
}

pub fn expected_position_variance(psi: &[Complex], dx: f64) -> f64 {
    let mean = expected_position(psi, dx);
    let n = psi.len();
    let mut s = 0.0;
    for (j, c) in psi.iter().enumerate() {
        let x = (j as f64 - n as f64 / 2.0) * dx;
        s += (x - mean).powi(2) * c.abs2();
    }
    s * dx
}
