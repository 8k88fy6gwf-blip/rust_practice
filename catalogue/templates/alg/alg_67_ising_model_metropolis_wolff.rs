//! Starter for Ising model Metropolis and Wolff cluster Monte Carlo.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct Ising {
    pub n: usize,
    pub spins: Vec<i8>,
    pub beta: f64,
    pub j: f64,
}
impl Ising {
    pub fn new(n: usize, beta: f64, j: f64) -> Self { todo!() }
    pub fn get(&self, x: usize, y: usize) -> i8 { todo!() }
    pub fn set(&mut self, x: usize, y: usize, s: i8) { todo!() }
    pub fn energy(&self) -> f64 { todo!() }
    pub fn magnetization(&self) -> f64 { todo!() }
    pub fn energy_per_site(&self) -> f64 { todo!() }
    pub fn metropolis_sweep(&mut self, rng: &mut Lcg) -> usize { todo!() }
    pub fn wolff_step(&mut self, rng: &mut Lcg) -> usize { todo!() }
    pub fn run_metropolis(&mut self, sweeps: usize, seed: u64) -> (f64, f64) { todo!() }
    pub fn run_wolff(&mut self, steps: usize, seed: u64) -> (f64, f64) { todo!() }
}
