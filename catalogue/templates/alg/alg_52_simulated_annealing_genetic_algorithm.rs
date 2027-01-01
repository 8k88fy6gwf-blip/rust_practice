//! Starter for simulated annealing and genetic algorithm metaheuristics.

#[derive(Debug, Clone)]
pub struct Rng { state: u64 }
impl Rng {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
    pub fn usize(&mut self, bound: usize) -> usize { todo!() }
}

pub fn simulated_annealing<F: Fn(&[usize]) -> f64>(
    n: usize, cost: F, iters: usize, seed: u64, t_start: f64, t_end: f64,
) -> (Vec<usize>, f64) { todo!() }

pub fn genetic_algorithm<F: Fn(&[u8]) -> f64>(
    pop_size: usize, genome_len: usize, generations: usize, seed: u64, fitness: F,
) -> (Vec<u8>, f64) { todo!() }
