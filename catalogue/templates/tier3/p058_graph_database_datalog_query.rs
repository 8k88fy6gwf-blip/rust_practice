//! Project 58: Graph Database & Datalog Query Engine
//!
//! Compressed Sparse Row (CSR) directed graph representation and semi-naive
//! Datalog fixpoint evaluation for transitive reachability.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsrGraph {
    pub num_nodes: usize,
    pub row_ptr: Vec<usize>,
    pub col_idx: Vec<usize>,
}

impl CsrGraph {
    /// Builds a CSR graph from directed edges `(src, dst)`, sorting and deduplicating neighbors.
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize)]) -> Self {
        let _ = (num_nodes, edges);
        todo!("build row_ptr and col_idx CSR arrays")
    }

    pub fn neighbors(&self, node: usize) -> &[usize] {
        let _ = node;
        todo!("slice outgoing neighbors of node")
    }
}

/// Evaluates all nodes reachable from `start` via paths of length >= 1 (sorted, unique).
pub fn reachable_from(graph: &CsrGraph, start: usize) -> Vec<usize> {
    let _ = (graph, start);
    todo!("run semi-naive frontier expansion until fixpoint")
}

/// Evaluates Datalog transitive closure `path(x,z)` over the graph (sorted, unique).
pub fn transitive_closure(graph: &CsrGraph) -> Vec<(usize, usize)> {
    let _ = graph;
    todo!("compute all reachable pairs (src, dst) via fixpoint iteration")
}
