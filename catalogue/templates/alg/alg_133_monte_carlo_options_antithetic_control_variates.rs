//! Starter for Monte Carlo option pricing with variance reduction.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
    pub fn normal(&mut self) -> f64 { todo!() }
}
pub fn black_scholes_call(s: f64, k: f64, r: f64, sigma: f64, t: f64) -> f64 { todo!() }
pub fn mc_call(s: f64, k: f64, r: f64, sigma: f64, t: f64, paths: usize, seed: u64) -> (f64, f64) { todo!() }
pub fn mc_call_antithetic(s: f64, k: f64, r: f64, sigma: f64, t: f64, pairs: usize, seed: u64) -> (f64, f64) { todo!() }
pub fn mc_call_control_variate(s: f64, k: f64, r: f64, sigma: f64, t: f64, paths: usize, seed: u64) -> (f64, f64) { todo!() }
