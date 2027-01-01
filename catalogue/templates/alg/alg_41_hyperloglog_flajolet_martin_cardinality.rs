//! Starter for HyperLogLog cardinality sketch.
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct HyperLogLog {
    p: u32,
    m: usize,
    registers: Vec<u8>,
    hash: fn(&[u8]) -> u64,
}

impl HyperLogLog {
    pub fn new(p: u32) -> Self { todo!() }
    pub fn precision(&self) -> u32 { todo!() }
    pub fn register_count(&self) -> usize { todo!() }
    pub fn add_hash(&mut self, h: u64) { todo!() }
    pub fn add(&mut self, bytes: &[u8]) { todo!() }
    pub fn merge(&mut self, other: &HyperLogLog) { todo!() }
    pub fn estimate(&self) -> f64 { todo!() }
    pub fn clear(&mut self) { todo!() }
}
