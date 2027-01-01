//! Starter for Word2Vec skip-gram with negative sampling.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct Word2Vec { pub input: Vec<Vec<f64>>, pub output: Vec<Vec<f64>>, pub dim: usize }
impl Word2Vec {
    pub fn train(sentences: &[Vec<usize>], vocab_size: usize, dim: usize, window: usize, epochs: usize, negative: usize, lr: f64, seed: u64) -> Self { todo!() }
    pub fn embedding(&self, word: usize) -> &[f64] { todo!() }
    pub fn cosine(a: &[f64], b: &[f64]) -> f64 { todo!() }
    pub fn nearest(&self, word: usize, k: usize) -> Vec<(usize, f64)> { todo!() }
}
