//! ALG-01: Dijkstra, Bidirectional Dijkstra & A* Search.
//!
//! Pure-`std` shortest-path algorithms over a Compressed Sparse Row (CSR)
//! directed weighted graph using `BinaryHeap<Reverse<...>>` and lazy
//! stale-entry skipping.

/// Directed weighted graph stored in Compressed Sparse Row (CSR) format.
#[derive(Debug, Clone)]
pub struct CsrGraph {
    num_nodes: usize,
    row_offsets: Vec<usize>,
    targets: Vec<usize>,
    weights: Vec<u64>,
    rev_row_offsets: Vec<usize>,
    rev_sources: Vec<usize>,
    rev_weights: Vec<u64>,
}

impl CsrGraph {
    /// Build a CSR graph (plus its reverse CSR for bidirectional search) from
    /// directed edges `(from, to, weight)`.
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize, u64)]) -> Self {
        let _ = (num_nodes, edges);
        todo!()
    }

    /// Number of nodes in the graph.
    pub fn num_nodes(&self) -> usize {
        let _ = self;
        todo!()
    }

    /// Outgoing neighbors `(target, weight)` of `node`.
    pub fn neighbors(&self, node: usize) -> impl Iterator<Item = (usize, u64)> + '_ {
        let _ = node;
        std::iter::empty::<(usize, u64)>()
    }

    /// Incoming neighbors `(source, weight)` of `node`.
    pub fn reverse_neighbors(&self, node: usize) -> impl Iterator<Item = (usize, u64)> + '_ {
        let _ = node;
        std::iter::empty::<(usize, u64)>()
    }
}

/// Classic single-source shortest path using Dijkstra's algorithm.
///
/// Returns `Some((total_distance, path))` from `src` to `dst`, or `None` if
/// `dst` is unreachable.
pub fn dijkstra(graph: &CsrGraph, src: usize, dst: usize) -> Option<(u64, Vec<usize>)> {
    let _ = (graph, src, dst);
    todo!()
}

/// Bidirectional meet-in-the-middle Dijkstra returning the shortest distance
/// from `src` to `dst`, or `None` if unreachable.
pub fn bidirectional_dijkstra(graph: &CsrGraph, src: usize, dst: usize) -> Option<u64> {
    let _ = (graph, src, dst);
    todo!()
}

/// A* shortest-path search guided by an admissible `heuristic(node)` estimate
/// of the remaining distance from `node` to `dst`.
///
/// Returns `Some((total_distance, path))` from `src` to `dst`, or `None` if
/// `dst` is unreachable.
pub fn astar<H>(graph: &CsrGraph, src: usize, dst: usize, heuristic: H) -> Option<(u64, Vec<usize>)>
where
    H: Fn(usize) -> u64,
{
    let _ = (graph, src, dst, heuristic);
    todo!()
}
