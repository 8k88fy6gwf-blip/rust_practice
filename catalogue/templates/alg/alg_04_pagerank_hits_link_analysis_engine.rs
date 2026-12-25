//! ALG-04: PageRank & HITS Link-Analysis Engine.
//!
//! Pure-`std` Compressed Sparse Row (CSR) directed graph representation with
//! PageRank power iteration (including dangling-node mass redistribution and
//! L1 convergence checks).

/// Directed graph stored in Compressed Sparse Row (CSR) format.
#[derive(Debug, Clone)]
pub struct LinkGraph {
    num_nodes: usize,
    row_offsets: Vec<usize>,
    targets: Vec<usize>,
    out_degrees: Vec<usize>,
}

impl LinkGraph {
    /// Construct a directed link graph from edges `(source, target)`.
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize)]) -> Self {
        let _ = (num_nodes, edges);
        todo!()
    }

    /// Number of nodes in the graph.
    pub fn num_nodes(&self) -> usize {
        let _ = self;
        todo!()
    }

    /// Out-degree of `node`.
    pub fn out_degree(&self, node: usize) -> usize {
        let _ = node;
        todo!()
    }
}

/// Compute PageRank scores by power iteration with teleportation `damping`,
/// redistributing dangling-node (out-degree 0) probability mass uniformly.
///
/// Stops when the L1 change `sum |r_new[i] - r[i]| < tol` or after `max_iter`
/// iterations.
pub fn pagerank(graph: &LinkGraph, damping: f64, max_iter: usize, tol: f64) -> Vec<f64> {
    let _ = (graph, damping, max_iter, tol);
    todo!()
}

/// Compute HITS `(hubs, authorities)` L2-normalized vectors via power iteration.
pub fn hits(graph: &LinkGraph, max_iter: usize, tol: f64) -> (Vec<f64>, Vec<f64>) {
    let _ = (graph, max_iter, tol);
    todo!()
}
