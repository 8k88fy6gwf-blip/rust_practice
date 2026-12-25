//! LC-06: Graph Traversal, Topological Sort & Bipartite Checker.
//!
//! Pure-`std` algorithms on flat adjacency lists (`0..n`).

/// Compute a valid topological ordering of a directed graph using Kahn's
/// algorithm, or return `None` if the graph contains a directed cycle.
pub fn kahn_toposort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let _ = (n, edges);
    todo!()
}

/// Return `true` if the directed graph contains at least one cycle.
pub fn has_directed_cycle(n: usize, edges: &[(usize, usize)]) -> bool {
    let _ = (n, edges);
    todo!()
}

/// Attempt to 2-color an undirected graph with colors `0` and `1`.
/// Returns `None` if the graph contains an odd cycle (not bipartite).
pub fn bipartite_coloring(n: usize, edges: &[(usize, usize)]) -> Option<Vec<u8>> {
    let _ = (n, edges);
    todo!()
}

/// Compute shortest unweighted distances from `src` in an undirected graph.
/// Unreachable nodes have value `None`.
pub fn bfs_shortest_distances(
    n: usize,
    edges: &[(usize, usize)],
    src: usize,
) -> Vec<Option<usize>> {
    let _ = (n, edges, src);
    todo!()
}
