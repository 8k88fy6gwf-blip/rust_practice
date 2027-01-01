//! Starter for cache hierarchy simulation.

#[derive(Debug, Clone, Copy)]
pub struct CacheConfig { pub sets: usize, pub ways: usize, pub line_size: usize, pub hit_latency: u64, pub miss_latency: u64 }
#[derive(Debug, Clone)]
pub struct CacheLevel { pub config: CacheConfig, lines: Vec<Vec<(bool, u64, u64)>>, clock: u64, pub hits: u64, pub misses: u64 }
impl CacheLevel {
    pub fn new(config: CacheConfig) -> Self { todo!() }
    pub fn access(&mut self, addr: u64) -> bool { todo!() }
    pub fn invalidate(&mut self) { todo!() }
    pub fn hit_rate(&self) -> f64 { todo!() }
}
#[derive(Debug, Clone)]
pub struct CacheHierarchy { pub l1: CacheLevel, pub l2: CacheLevel, pub total_accesses: u64, pub l1_hits: u64, pub l2_hits: u64, pub dram_accesses: u64, pub cycles: u64 }
impl CacheHierarchy {
    pub fn new(l1: CacheConfig, l2: CacheConfig) -> Self { todo!() }
    pub fn access(&mut self, addr: u64) -> bool { todo!() }
    pub fn amat(&self) -> f64 { todo!() }
    pub fn l1_hit_rate(&self) -> f64 { todo!() }
    pub fn l2_hit_rate(&self) -> f64 { todo!() }
    pub fn access_many(&mut self, addrs: &[u64]) -> u64 { todo!() }
}
