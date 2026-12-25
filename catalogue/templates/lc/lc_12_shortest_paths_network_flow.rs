//! LC-12: Shortest Paths & Network Flow (Dijkstra & Dinic).
//!
//! Pure-`std` non-negative weighted shortest paths and Dinic's maximum-flow
//! algorithm with level-graph BFS and current-arc DFS optimization.

/// Compute shortest distances from `src` in a directed graph with non-negative
/// edge weights `(u, v, w)`. Unreachable vertices return `None`.
pub fn dijkstra(n: usize, edges: &[(usize, usize, u64)], src: usize) -> Vec<Option<u64>> {
    let _ = (n, edges, src);
    todo!()
}

#[allow(dead_code)]
#[derive(Clone)]
struct FlowEdge {
    to: usize,
    rev: usize,
    cap: i64,
}

/// Dinic's maximum-flow network over vertices `0..n`.
pub struct Dinic {
    graph: Vec<Vec<FlowEdge>>,
    level: Vec<i32>,
    iter: Vec<usize>,
}

impl Dinic {
    /// Create a flow network with `n` vertices and no edges.
    pub fn new(n: usize) -> Self {
        let _ = FlowEdge {
            to: 0,
            rev: 0,
            cap: 0,
        };
        let _ = n;
        todo!()
    }

    /// Add a directed edge `from -> to` with capacity `cap` (and its 0-capacity
    /// reverse residual edge).
    pub fn add_edge(&mut self, from: usize, to: usize, cap: i64) {
        let _ = (&mut self.graph, from, to, cap);
        todo!()
    }

    /// Compute the maximum flow from source `s` to sink `t`.
    pub fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        let _ = (&mut self.level, &mut self.iter, s, t);
        todo!()
    }
}
