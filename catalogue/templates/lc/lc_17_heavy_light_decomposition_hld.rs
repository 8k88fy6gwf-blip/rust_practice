//! LC-17: Heavy-Light Decomposition (HLD) Path Queries & LCA.
//!
//! Pure-`std` iterative Heavy-Light Decomposition backed by an iterative
//! segment tree supporting O(log^2 n) path-sum queries, O(log n) point updates,
//! and O(log n) lowest common ancestor queries on trees with `n` vertices.

/// Heavy-Light Decomposition over a rooted tree (`0..n`).
pub struct Hld {
    n: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    head: Vec<usize>,
    pos: Vec<usize>,
    seg: Vec<i64>,
}

impl Hld {
    /// Build an HLD over the tree defined by `edges` and initial vertex `values`.
    pub fn new(values: &[i64], edges: &[(usize, usize)]) -> Self {
        let _ = (values, edges);
        todo!()
    }

    /// Set the value of vertex `u` to `val`.
    pub fn set_value(&mut self, u: usize, val: i64) {
        let _ = (self.n, &self.pos, &mut self.seg, u, val);
        todo!()
    }

    /// Add `delta` to the value of vertex `u`.
    pub fn add_value(&mut self, u: usize, delta: i64) {
        let _ = (u, delta);
        todo!()
    }

    /// Return the lowest common ancestor of `u` and `v`.
    pub fn lca(&self, u: usize, v: usize) -> usize {
        let _ = (&self.parent, &self.depth, &self.head, u, v);
        todo!()
    }

    /// Return the sum of vertex values on the unique path between `u` and `v`.
    pub fn path_sum(&self, u: usize, v: usize) -> i64 {
        let _ = (u, v);
        todo!()
    }
}
