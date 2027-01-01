//! Tiny real-amplitude quantum statevector lab (H, X, CNOT) with measurement probabilities.

#[derive(Debug, Clone, PartialEq)]
pub struct State { pub n: usize, pub amps: Vec<f64> }

impl State {
    pub fn new(n: usize) -> Self {
        let mut amps = vec![0.0; 1 << n];
        amps[0] = 1.0;
        Self { n, amps }
    }
    pub fn h(&mut self, q: usize) {
        let bit = 1usize << q;
        let s = 1.0 / 2f64.sqrt();
        let mut i = 0;
        while i < self.amps.len() {
            for off in 0..bit {
                let a0 = self.amps[i + off];
                let a1 = self.amps[i + off + bit];
                self.amps[i + off] = s * (a0 + a1);
                self.amps[i + off + bit] = s * (a0 - a1);
            }
            i += bit << 1;
        }
    }
    pub fn x(&mut self, q: usize) {
        let bit = 1usize << q;
        for i in 0..self.amps.len() {
            if i & bit == 0 { self.amps.swap(i, i | bit); }
        }
    }
    pub fn cnot(&mut self, control: usize, target: usize) {
        let cm = 1usize << control;
        let tm = 1usize << target;
        for i in 0..self.amps.len() {
            if i & cm != 0 && i & tm == 0 { self.amps.swap(i, i | tm); }
        }
    }
    pub fn probabilities(&self) -> Vec<f64> { self.amps.iter().map(|a| a * a).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bell_state_has_equal_correlated_outcomes() {
        let mut s = State::new(2);
        s.h(0);
        s.cnot(0, 1);
        let p = s.probabilities();
        assert!((p[0] - 0.5).abs() < 1e-12 && (p[3] - 0.5).abs() < 1e-12);
        assert!(p[1].abs() < 1e-12 && p[2].abs() < 1e-12);
    }

    #[test]
    fn x_and_h_double_are_identity() {
        let mut s = State::new(1);
        s.x(0);
        assert_eq!(s.probabilities(), vec![0.0, 1.0]);
        s.h(0); s.h(0);
        assert!((s.probabilities()[1] - 1.0).abs() < 1e-12);
    }
}
