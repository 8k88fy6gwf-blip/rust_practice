//! Starter for Count-Min Sketch and Misra-Gries heavy hitters.
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CountMinSketch {
    width: usize,
    depth: usize,
    counts: Vec<u32>,
    seeds: Vec<u64>,
}

impl CountMinSketch {
    pub fn new(width: usize, depth: usize) -> Self { todo!() }
    pub fn add_hash(&mut self, hash: u64, delta: u32) { todo!() }
    pub fn add(&mut self, item: &[u8], delta: u32) { todo!() }
    pub fn estimate_hash(&self, hash: u64) -> u32 { todo!() }
    pub fn estimate(&self, item: &[u8]) -> u32 { todo!() }
    pub fn width(&self) -> usize { todo!() }
    pub fn depth(&self) -> usize { todo!() }
}

#[derive(Debug, Clone, Default)]
pub struct MisraGries {
    k: usize,
    counters: HashMap<u64, u64>,
    processed: u64,
}

impl MisraGries {
    pub fn new(k: usize) -> Self { todo!() }
    pub fn add_hash(&mut self, hash: u64) { todo!() }
    pub fn add(&mut self, item: &[u8]) { todo!() }
    pub fn candidates(&self) -> Vec<(u64, u64)> { todo!() }
    pub fn estimate_lower_bound(&self, hash: u64) -> u64 { todo!() }
    pub fn processed(&self) -> u64 { todo!() }
}
