//! Starter for min-cost max-flow (successive shortest paths).

#[derive(Debug, Clone, Copy)]
pub struct McmfEdge { pub from: usize, pub to: usize, pub cap: i64, pub cost: i64, pub flow: i64 }

#[derive(Debug, Clone)]
pub struct MinCostFlow {
    pub n: usize,
    pub edges: Vec<McmfEdge>,
    adj: Vec<Vec<usize>>,
}

impl MinCostFlow {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64, cost: i64) { todo!() }
    pub fn edge_flow(&self, u: usize, v: usize) -> i64 { todo!() }
    pub fn min_cost_max_flow(&mut self, s: usize, t: usize) -> (i64, i64) { todo!() }
    pub fn min_cost_flow_of_value(&mut self, s: usize, t: usize, target: i64) -> Option<(i64, i64)> { todo!() }
}
