//! Starter for Dinic and push-relabel max flow.

#[derive(Debug, Clone, Copy)]
pub struct FlowEdge { pub from: usize, pub to: usize, pub cap: i64, pub flow: i64 }

#[derive(Debug, Clone)]
pub struct FlowNetwork {
    pub n: usize,
    pub edges: Vec<FlowEdge>,
    adj: Vec<Vec<usize>>,
}

impl FlowNetwork {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64) { todo!() }
    pub fn edge_flow(&self, u: usize, v: usize) -> i64 { todo!() }
    pub fn flow_value(&self, s: usize) -> i64 { todo!() }
    pub fn max_flow_dinic(&mut self, s: usize, t: usize) -> i64 { todo!() }
    pub fn max_flow_push_relabel(&mut self, s: usize, t: usize) -> i64 { todo!() }
    pub fn min_cut_reachable(&self, s: usize) -> Vec<bool> { todo!() }
}
