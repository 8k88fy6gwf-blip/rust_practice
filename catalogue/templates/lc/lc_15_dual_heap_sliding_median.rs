//! LC-15: Dual-Heap Sliding Median & Persistent Segment Tree.
//!
//! Pure-`std` streaming median, lazy-deletion sliding-window median, and
//! arena-backed persistent versioned array via structural sharing.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Exact streaming median maintained by balanced lower (max) and upper (min) heaps.
pub struct RunningMedian {
    lower: BinaryHeap<i64>,
    upper: BinaryHeap<Reverse<i64>>,
}

impl Default for RunningMedian {
    fn default() -> Self {
        Self::new()
    }
}

impl RunningMedian {
    pub fn new() -> Self {
        let _ = (BinaryHeap::<i64>::new(), BinaryHeap::<Reverse<i64>>::new());
        todo!()
    }

    pub fn push(&mut self, value: i64) {
        let _ = (&mut self.lower, &mut self.upper, value);
        todo!()
    }

    pub fn median(&self) -> Option<f64> {
        let _ = (&self.lower, &self.upper);
        todo!()
    }
}

/// Return the median of every contiguous window of size `k` using dual heaps
/// with lazy deletion. Returns an empty vector if `k == 0` or `k > nums.len()`.
pub fn sliding_window_median(nums: &[i64], k: usize) -> Vec<f64> {
    let _ = (nums, k);
    todo!()
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct PNode {
    left: usize,
    right: usize,
    val: i64,
}

/// Persistent versioned array backed by a path-copying segment tree in a flat arena.
pub struct PersistentArray {
    n: usize,
    nodes: Vec<PNode>,
    roots: Vec<usize>,
}

impl PersistentArray {
    /// Create version `0` initialized with `initial`.
    pub fn from_slice(initial: &[i64]) -> Self {
        let _ = PNode {
            left: 0,
            right: 0,
            val: 0,
        };
        let _ = initial;
        todo!()
    }

    /// Create a new version from `version` with index `idx` set to `val`,
    /// leaving all prior versions unchanged. Returns the new version id.
    pub fn update(&mut self, version: usize, idx: usize, val: i64) -> usize {
        let _ = (self.n, &mut self.nodes, &mut self.roots, version, idx, val);
        todo!()
    }

    /// Read the element at `idx` in historical `version`.
    pub fn get(&self, version: usize, idx: usize) -> i64 {
        let _ = (version, idx);
        todo!()
    }

    /// Return the total number of stored versions.
    pub fn versions(&self) -> usize {
        self.roots.len()
    }
}
