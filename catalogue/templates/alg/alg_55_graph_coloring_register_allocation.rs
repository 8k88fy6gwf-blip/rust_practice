//! Starter for graph-coloring register allocation.
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct InterferenceGraph {
    n: usize,
    adj: Vec<BTreeSet<usize>>,
}

impl InterferenceGraph {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn add_edge(&mut self, u: usize, v: usize) { todo!() }
    pub fn degree(&self, v: usize) -> usize { todo!() }
    pub fn neighbors(&self, v: usize) -> Vec<usize> { todo!() }
    pub fn edge_count(&self) -> usize { todo!() }
    pub fn n(&self) -> usize { todo!() }
}

pub fn build_interference_graph(live_ranges: &[(usize, usize)]) -> InterferenceGraph { todo!() }
pub fn chaitin_briggs(graph: &InterferenceGraph, k: usize) -> Option<Vec<usize>> { todo!() }
pub fn allocate_registers(live_ranges: &[(usize, usize)], k: usize) -> Option<Vec<usize>> { todo!() }
pub fn verify_coloring(graph: &InterferenceGraph, coloring: &[usize], k: usize) -> bool { todo!() }
