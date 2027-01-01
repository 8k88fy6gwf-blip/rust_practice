//! Min-cost max-flow using successive shortest augmenting paths with SPFA,
//! supporting negative edge costs and returning (flow, cost).

use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub struct McmfEdge { pub from: usize, pub to: usize, pub cap: i64, pub cost: i64, pub flow: i64 }

#[derive(Debug, Clone)]
pub struct MinCostFlow {
    pub n: usize,
    pub edges: Vec<McmfEdge>,
    adj: Vec<Vec<usize>>,
}

impl MinCostFlow {
    pub fn new(n: usize) -> Self { Self { n, edges: Vec::new(), adj: vec![Vec::new(); n] } }
    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64, cost: i64) {
        assert!(u < self.n && v < self.n && cap >= 0);
        let i = self.edges.len();
        self.edges.push(McmfEdge { from: u, to: v, cap, cost, flow: 0 });
        self.edges.push(McmfEdge { from: v, to: u, cap: 0, cost: -cost, flow: 0 });
        self.adj[u].push(i);
        self.adj[v].push(i + 1);
    }
    fn residual(&self, i: usize) -> i64 {
        let e = self.edges[i];
        if i % 2 == 0 { e.cap - e.flow } else { e.flow }
    }
    fn push(&mut self, i: usize, delta: i64) {
        if i % 2 == 0 { self.edges[i].flow += delta; } else { self.edges[i - 1].flow -= delta; }
    }
    pub fn edge_flow(&self, u: usize, v: usize) -> i64 {
        self.edges.iter().filter(|e| e.from == u && e.to == v && e.cap > 0).map(|e| e.flow).sum()
    }

    pub fn min_cost_max_flow(&mut self, s: usize, t: usize) -> (i64, i64) {
        assert!(s < self.n && t < self.n && s != t);
        let mut total_flow = 0i64;
        let mut total_cost = 0i64;
        loop {
            let mut dist = vec![i64::MAX / 4; self.n];
            let mut prev_edge = vec![usize::MAX; self.n];
            let mut in_queue = vec![false; self.n];
            let mut q = VecDeque::new();
            dist[s] = 0;
            q.push_back(s);
            in_queue[s] = true;
            while let Some(u) = q.pop_front() {
                in_queue[u] = false;
                for &i in &self.adj[u] {
                    let e = self.edges[i];
                    if self.residual(i) > 0 && dist[u] + e.cost < dist[e.to] {
                        dist[e.to] = dist[u] + e.cost;
                        prev_edge[e.to] = i;
                        if !in_queue[e.to] { in_queue[e.to] = true; q.push_back(e.to); }
                    }
                }
            }
            if prev_edge[t] == usize::MAX { break; }
            let mut aug = i64::MAX / 4;
            let mut v = t;
            while v != s {
                let i = prev_edge[v];
                aug = aug.min(self.residual(i));
                v = self.edges[i].from;
            }
            let mut v = t;
            while v != s {
                let i = prev_edge[v];
                self.push(i, aug);
                v = self.edges[i].from;
            }
            total_flow += aug;
            total_cost += aug * dist[t];
        }
        (total_flow, total_cost)
    }

    pub fn min_cost_flow_of_value(&mut self, s: usize, t: usize, target: i64) -> Option<(i64, i64)> {
        let (f, c) = self.min_cost_max_flow(s, t);
        if f >= target { Some((target, c)) } else { None }
    }
}
