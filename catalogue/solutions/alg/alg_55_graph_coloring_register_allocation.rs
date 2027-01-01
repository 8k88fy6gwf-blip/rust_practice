//! Chaitin-Briggs simplify/select graph-coloring register allocator and
//! interference-graph construction from live intervals.

use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct InterferenceGraph {
    n: usize,
    adj: Vec<BTreeSet<usize>>,
}

impl InterferenceGraph {
    pub fn new(n: usize) -> Self { Self { n, adj: vec![BTreeSet::new(); n] } }
    pub fn add_edge(&mut self, u: usize, v: usize) {
        assert!(u < self.n && v < self.n);
        if u != v { self.adj[u].insert(v); self.adj[v].insert(u); }
    }
    pub fn degree(&self, v: usize) -> usize { self.adj[v].len() }
    pub fn neighbors(&self, v: usize) -> Vec<usize> { self.adj[v].iter().copied().collect() }
    pub fn edge_count(&self) -> usize { self.adj.iter().map(|s| s.len()).sum::<usize>() / 2 }
    pub fn n(&self) -> usize { self.n }
}

pub fn build_interference_graph(live_ranges: &[(usize, usize)]) -> InterferenceGraph {
    let mut g = InterferenceGraph::new(live_ranges.len());
    for i in 0..live_ranges.len() {
        for j in i + 1..live_ranges.len() {
            let (a, b) = (live_ranges[i], live_ranges[j]);
            if a.0 < b.1 && b.0 < a.1 { g.add_edge(i, j); }
        }
    }
    g
}

pub fn chaitin_briggs(graph: &InterferenceGraph, k: usize) -> Option<Vec<usize>> {
    let n = graph.n();
    if k == 0 { return if n == 0 { Some(Vec::new()) } else { None }; }
    let mut adj = vec![BTreeSet::new(); n];
    for v in 0..n { for u in graph.neighbors(v) { adj[v].insert(u); } }
    let mut active = vec![true; n];
    let mut stack = Vec::with_capacity(n);
    for _ in 0..n {
        let low = (0..n).find(|&v| active[v] && adj[v].len() < k);
        let chosen = low.unwrap_or_else(|| {
            (0..n).filter(|&v| active[v]).max_by_key(|&v| adj[v].len()).unwrap()
        });
        active[chosen] = false;
        // Remove chosen from neighbors so degrees reflect the remaining graph.
        for u in adj[chosen].iter().copied().collect::<Vec<_>>() {
            adj[u].remove(&chosen);
        }
        stack.push(chosen);
    }
    let mut colors = vec![usize::MAX; n];
    for &v in stack.iter().rev() {
        let mut used = vec![false; k];
        for u in graph.neighbors(v) {
            if colors[u] < k { used[colors[u]] = true; }
        }
        let color = used.iter().position(|&u| !u)?;
        colors[v] = color;
    }
    Some(colors)
}

pub fn allocate_registers(live_ranges: &[(usize, usize)], k: usize) -> Option<Vec<usize>> {
    let graph = build_interference_graph(live_ranges);
    chaitin_briggs(&graph, k)
}

pub fn verify_coloring(graph: &InterferenceGraph, coloring: &[usize], k: usize) -> bool {
    if coloring.len() != graph.n() { return false; }
    if coloring.iter().any(|&c| c >= k) { return false; }
    for v in 0..graph.n() {
        for u in graph.neighbors(v) {
            if coloring[u] == coloring[v] { return false; }
        }
    }
    true
}
