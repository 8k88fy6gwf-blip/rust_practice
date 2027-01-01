//! Starter for Sobol QMC and variance reduction.

pub fn sobol_point(index: u32) -> (f64, f64) { todo!() }
pub fn sobol_sequence(n: usize) -> Vec<(f64, f64)> { todo!() }
pub fn sobol_integrate<F: Fn(f64, f64) -> f64>(f: F, n: usize) -> f64 { todo!() }
#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}
pub fn plain_mc_integrate<F: Fn(f64) -> f64>(f: F, n: usize, seed: u64) -> (f64, f64) { todo!() }
pub fn antithetic_integrate<F: Fn(f64) -> f64>(f: F, pairs: usize, seed: u64) -> (f64, f64) { todo!() }
pub fn control_variate_estimate(g: &[f64], h: &[f64], known_h_mean: f64) -> Option<f64> { todo!() }
