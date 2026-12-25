//! LC-11: Generic Segment Tree & Fenwick (BIT) Range-Query Crate.
//!
//! Pure-`std` 1-indexed Binary Indexed Tree, generic associative `Monoid`
//! segment tree, and lazy-propagation range-add / range-sum segment tree.

/// 1-indexed Fenwick Tree (Binary Indexed Tree) for prefix and range sums.
pub struct FenwickTree {
    n: usize,
    bit: Vec<i64>,
}

impl FenwickTree {
    /// Allocate a zero-initialized Fenwick tree of length `n`.
    pub fn new(n: usize) -> Self {
        let _ = n;
        todo!()
    }

    /// Build a Fenwick tree from an initial slice in O(n) time.
    pub fn from_slice(values: &[i64]) -> Self {
        let _ = values;
        todo!()
    }

    /// Add `delta` to element at 0-based index `idx`.
    pub fn add(&mut self, idx: usize, delta: i64) {
        let _ = (self.n, &mut self.bit, idx, delta);
        todo!()
    }

    /// Return the inclusive prefix sum `0..=idx`.
    pub fn prefix_sum(&self, idx: usize) -> i64 {
        let _ = (self.n, &self.bit, idx);
        todo!()
    }

    /// Return the inclusive range sum `l..=r`. Returns `0` when `l > r`.
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        let _ = (l, r);
        todo!()
    }
}

/// Associative monoid used to parameterize `SegTree<M>`.
pub trait Monoid: Clone {
    fn identity() -> Self;
    fn combine(&self, other: &Self) -> Self;
}

/// Iterative bottom-up segment tree over any associative `Monoid`.
pub struct SegTree<M: Monoid> {
    n: usize,
    tree: Vec<M>,
}

impl<M: Monoid> SegTree<M> {
    /// Build a segment tree from `values`.
    pub fn from_slice(values: &[M]) -> Self {
        let _ = values;
        todo!()
    }

    /// Set 0-based index `idx` to `val`.
    pub fn set(&mut self, idx: usize, val: M) {
        let _ = (self.n, &mut self.tree, idx, val);
        todo!()
    }

    /// Fold the inclusive range `l..=r` under `M::combine`.
    pub fn query(&self, l: usize, r: usize) -> M {
        let _ = (l, r);
        todo!()
    }
}

/// Lazy-propagation segment tree supporting O(log n) range addition and
/// range sum queries over inclusive intervals `[l, r]`.
pub struct LazySegTree {
    n: usize,
    tree: Vec<i64>,
    lazy: Vec<i64>,
}

impl LazySegTree {
    /// Build a lazy segment tree initialized with `values`.
    pub fn from_slice(values: &[i64]) -> Self {
        let _ = values;
        todo!()
    }

    /// Add `delta` to every element in inclusive range `l..=r`.
    pub fn range_add(&mut self, l: usize, r: usize, delta: i64) {
        let _ = (self.n, &mut self.tree, &mut self.lazy, l, r, delta);
        todo!()
    }

    /// Return the sum of all elements in inclusive range `l..=r`.
    pub fn range_sum(&mut self, l: usize, r: usize) -> i64 {
        let _ = (l, r);
        todo!()
    }
}
