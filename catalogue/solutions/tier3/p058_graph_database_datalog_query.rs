//! Project 58: Graph Database & Datalog Query Engine

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsrGraph {
    pub num_nodes: usize,
    pub row_ptr: Vec<usize>,
    pub col_idx: Vec<usize>,
}

impl CsrGraph {
    /// Builds a CSR graph from directed edges `(src, dst)`, sorting and deduplicating neighbors.
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize)]) -> Self {
        let mut adj = vec![Vec::new(); num_nodes];
        for &(u, v) in edges {
            if u < num_nodes && v < num_nodes {
                adj[u].push(v);
            }
        }
        let mut row_ptr = Vec::with_capacity(num_nodes + 1);
        let mut col_idx = Vec::new();
        row_ptr.push(0);
        for mut list in adj {
            list.sort_unstable();
            list.dedup();
            col_idx.extend_from_slice(&list);
            row_ptr.push(col_idx.len());
        }
        Self {
            num_nodes,
            row_ptr,
            col_idx,
        }
    }

    pub fn neighbors(&self, node: usize) -> &[usize] {
        let start = self.row_ptr[node];
        let end = self.row_ptr[node + 1];
        &self.col_idx[start..end]
    }
}

/// Evaluates all nodes reachable from `start` via paths of length >= 1 (sorted, unique).
pub fn reachable_from(graph: &CsrGraph, start: usize) -> Vec<usize> {
    let mut seen = vec![false; graph.num_nodes];
    let mut frontier = Vec::new();
    for &next in graph.neighbors(start) {
        if !seen[next] {
            seen[next] = true;
            frontier.push(next);
        }
    }
    while !frontier.is_empty() {
        let mut delta = Vec::new();
        for u in frontier {
            for &v in graph.neighbors(u) {
                if !seen[v] {
                    seen[v] = true;
                    delta.push(v);
                }
            }
        }
        frontier = delta;
    }
    seen.into_iter()
        .enumerate()
        .filter_map(|(node, ok)| ok.then_some(node))
        .collect()
}

/// Evaluates Datalog transitive closure `path(x,z)` over the graph (sorted, unique).
pub fn transitive_closure(graph: &CsrGraph) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for src in 0..graph.num_nodes {
        for dst in reachable_from(graph, src) {
            pairs.push((src, dst));
        }
    }
    pairs
}
