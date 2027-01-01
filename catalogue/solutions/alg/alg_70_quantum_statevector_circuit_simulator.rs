//! Pure-state quantum circuit simulator (statevector) with single-qubit gates,
//! controlled gates, measurement probabilities and seeded projective collapse.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct C { pub re: f64, pub im: f64 }
impl C {
    pub fn new(re: f64, im: f64) -> Self { Self { re, im } }
    pub fn add(self, o: C) -> C { C::new(self.re + o.re, self.im + o.im) }
    pub fn sub(self, o: C) -> C { C::new(self.re - o.re, self.im - o.im) }
    pub fn mul(self, o: C) -> C { C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re) }
    pub fn scale(self, s: f64) -> C { C::new(self.re * s, self.im * s) }
    pub fn conj(self) -> C { C::new(self.re, -self.im) }
    pub fn abs2(self) -> f64 { self.re * self.re + self.im * self.im }
    pub fn from_polar(r: f64, theta: f64) -> C { C::new(r * theta.cos(), r * theta.sin()) }
    pub fn exp_i(theta: f64) -> C { C::new(theta.cos(), theta.sin()) }
}

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493) } }
    pub fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Debug, Clone)]
pub struct QuantumCircuit { pub n: usize, pub state: Vec<C> }

impl QuantumCircuit {
    pub fn new(n: usize) -> Self {
        assert!(n <= 24, "statevector too large");
        let mut state = vec![C::new(0.0, 0.0); 1 << n];
        state[0] = C::new(1.0, 0.0);
        Self { n, state }
    }
    pub fn norm(&self) -> f64 { self.state.iter().map(|c| c.abs2()).sum() }

    fn apply_1q(&mut self, q: usize, g: [[C; 2]; 2]) {
        assert!(q < self.n);
        let bit = 1usize << q;
        let dim = 1usize << self.n;
        let mut i = 0;
        while i < dim {
            for off in 0..bit {
                let i0 = i + off;
                let i1 = i0 + bit;
                let a0 = self.state[i0];
                let a1 = self.state[i1];
                self.state[i0] = g[0][0].mul(a0).add(g[0][1].mul(a1));
                self.state[i1] = g[1][0].mul(a0).add(g[1][1].mul(a1));
            }
            i += bit << 1;
        }
    }

    pub fn h(&mut self, q: usize) {
        let s = 1.0 / 2f64.sqrt();
        self.apply_1q(q, [[C::new(s, 0.0), C::new(s, 0.0)], [C::new(s, 0.0), C::new(-s, 0.0)]]);
    }
    pub fn x(&mut self, q: usize) {
        self.apply_1q(q, [[C::new(0.0, 0.0), C::new(1.0, 0.0)], [C::new(1.0, 0.0), C::new(0.0, 0.0)]]);
    }
    pub fn y(&mut self, q: usize) {
        self.apply_1q(q, [[C::new(0.0, 0.0), C::new(0.0, -1.0)], [C::new(0.0, 1.0), C::new(0.0, 0.0)]]);
    }
    pub fn z(&mut self, q: usize) {
        self.apply_1q(q, [[C::new(1.0, 0.0), C::new(0.0, 0.0)], [C::new(0.0, 0.0), C::new(-1.0, 0.0)]]);
    }
    pub fn s(&mut self, q: usize) {
        self.apply_1q(q, [[C::new(1.0, 0.0), C::new(0.0, 0.0)], [C::new(0.0, 0.0), C::new(0.0, 1.0)]]);
    }
    pub fn t(&mut self, q: usize) {
        let a = C::exp_i(PI / 4.0);
        self.apply_1q(q, [[C::new(1.0, 0.0), C::new(0.0, 0.0)], [C::new(0.0, 0.0), a]]);
    }
    pub fn rx(&mut self, q: usize, theta: f64) {
        let c = (theta / 2.0).cos();
        let s = (theta / 2.0).sin();
        self.apply_1q(q, [[C::new(c, 0.0), C::new(0.0, -s)], [C::new(0.0, -s), C::new(c, 0.0)]]);
    }
    pub fn ry(&mut self, q: usize, theta: f64) {
        let c = (theta / 2.0).cos();
        let s = (theta / 2.0).sin();
        self.apply_1q(q, [[C::new(c, 0.0), C::new(-s, 0.0)], [C::new(s, 0.0), C::new(c, 0.0)]]);
    }
    pub fn rz(&mut self, q: usize, theta: f64) {
        self.apply_1q(q, [[C::exp_i(-theta / 2.0), C::new(0.0, 0.0)], [C::new(0.0, 0.0), C::exp_i(theta / 2.0)]]);
    }
    pub fn phase(&mut self, q: usize, theta: f64) {
        self.apply_1q(q, [[C::new(1.0, 0.0), C::new(0.0, 0.0)], [C::new(0.0, 0.0), C::exp_i(theta)]]);
    }
    pub fn cnot(&mut self, control: usize, target: usize) {
        assert!(control < self.n && target < self.n && control != target);
        let cmask = 1usize << control;
        let tmask = 1usize << target;
        for i in 0..(1usize << self.n) {
            if i & cmask != 0 && i & tmask == 0 {
                let j = i | tmask;
                self.state.swap(i, j);
            }
        }
    }
    pub fn cz(&mut self, control: usize, target: usize) {
        assert!(control != target && control < self.n && target < self.n);
        let mask = (1usize << control) | (1usize << target);
        for (i, amp) in self.state.iter_mut().enumerate() {
            if i & mask == mask { *amp = amp.scale(-1.0); }
        }
    }
    pub fn swap(&mut self, a: usize, b: usize) {
        assert!(a < self.n && b < self.n);
        self.cnot(a, b);
        self.cnot(b, a);
        self.cnot(a, b);
    }

    pub fn probabilities(&self) -> Vec<f64> { self.state.iter().map(|c| c.abs2()).collect() }

    pub fn measure(&mut self, q: usize, rng: &mut Lcg) -> u8 {
        assert!(q < self.n);
        let mask = 1usize << q;
        let prob1: f64 = self.state.iter().enumerate().filter(|(i, _)| i & mask != 0).map(|(_, c)| c.abs2()).sum();
        let outcome = if rng.next_f64() < prob1 { 1u8 } else { 0u8 };
        for (i, amp) in self.state.iter_mut().enumerate() {
            let bit = if i & mask != 0 { 1u8 } else { 0u8 };
            if bit != outcome { *amp = C::new(0.0, 0.0); }
        }
        let norm = self.norm().sqrt();
        if norm > 0.0 { for amp in &mut self.state { *amp = amp.scale(1.0 / norm); } }
        outcome
    }

    pub fn expectation_z(&self, q: usize) -> f64 {
        assert!(q < self.n);
        let mask = 1usize << q;
        self.state.iter().enumerate().map(|(i, c)| if i & mask == 0 { c.abs2() } else { -c.abs2() }).sum()
    }
}
