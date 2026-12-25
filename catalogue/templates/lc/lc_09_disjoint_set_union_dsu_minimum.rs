//! LC-09: Disjoint Set Union (DSU) & Minimum Spanning Tree.
//!
//! Pure-`std` iterative path-halving union-by-size DSU and Kruskal's MST.

/// Disjoint Set Union supporting near-O(1) amortized union and connectivity queries.
pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl Dsu {
    /// Initialize `n` singleton components `0..n`.
    pub fn new(n: usize) -> Self {
        let _ = n;
        todo!()
    }

    /// Find the representative root of `x` with iterative path halving.
    pub fn find(&mut self, x: usize) -> usize {
        let _ = (&mut self.parent, x);
        todo!()
    }

    /// Merge the components containing `a` and `b`. Returns `true` if they were
    /// previously distinct.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let _ = (&mut self.size, &mut self.components, a, b);
        todo!()
    }

    /// Return `true` if `a` and `b` belong to the same component.
    pub fn same_set(&mut self, a: usize, b: usize) -> bool {
        let _ = (a, b);
        todo!()
    }

    /// Return the cardinality of the component containing `x`.
    pub fn component_size(&mut self, x: usize) -> usize {
        let _ = x;
        todo!()
    }

    /// Return the current number of disjoint components.
    pub fn components(&self) -> usize {
        self.components
    }
}

/// Weighted undirected graph edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub u: usize,
    pub v: usize,
    pub w: i64,
}

/// Compute a Minimum Spanning Tree with Kruskal's algorithm.
/// Returns `Some((total_weight, chosen_edges))`, or `None` if disconnected.
pub fn kruskal_mst(n: usize, edges: &[Edge]) -> Option<(i64, Vec<Edge>)> {
    let _ = (n, edges);
    todo!()
}
