//! Starter for vector clocks and causal broadcast.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorClock { pub clock: Vec<u64> }
impl VectorClock {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn tick(&mut self, process: usize) { todo!() }
    pub fn merge(&mut self, other: &VectorClock) { todo!() }
    pub fn happens_before(&self, other: &VectorClock) -> bool { todo!() }
    pub fn concurrent(&self, other: &VectorClock) -> bool { todo!() }
    pub fn get(&self, i: usize) -> u64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct CausalBroadcast { pub n: usize, pub clocks: Vec<VectorClock>, delivered: Vec<(usize, String)> }
impl CausalBroadcast {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn broadcast(&mut self, sender: usize, message: &str) -> (Vec<u64>, String) { todo!() }
    pub fn receive(&mut self, receiver: usize, sender: usize, clock: Vec<u64>, message: String) -> Vec<(usize, String)> { todo!() }
    pub fn pending_count(&self) -> usize { todo!() }
    pub fn delivered_count(&self, receiver: usize) -> usize { todo!() }
}
pub fn topological_sort_causal(events: &[(usize, Vec<u64>)]) -> Option<Vec<usize>> { todo!() }
