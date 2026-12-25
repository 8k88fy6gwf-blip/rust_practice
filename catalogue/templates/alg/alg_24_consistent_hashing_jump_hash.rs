//! ALG-24: Consistent Hashing, Jump Hash & Maglev.
//!
//! Pure-`std` implementations of Google's O(ln n) Jump Consistent Hash and
//! Karger's virtual-node consistent hash ring (`BTreeMap`).

use std::collections::BTreeMap;

/// Compute the bucket index in `0..num_buckets` using Google's Jump Consistent Hash.
///
/// Panics if `num_buckets == 0`.
pub fn jump_consistent_hash(key: u64, num_buckets: i32) -> i32 {
    let _ = (key, num_buckets);
    todo!()
}

/// Virtual-node consistent hash ring backed by a sorted `BTreeMap`.
#[derive(Debug, Clone)]
pub struct HashRing {
    vnodes: usize,
    ring: BTreeMap<u64, String>,
}

impl HashRing {
    /// Create a new ring where each physical node gets `vnodes` replicas.
    pub fn new(vnodes: usize) -> Self {
        Self {
            vnodes: vnodes.max(1),
            ring: BTreeMap::new(),
        }
    }

    /// Add a physical node and all of its virtual-node replicas.
    pub fn add_node(&mut self, node: &str) {
        let _ = node;
        todo!()
    }

    /// Remove a physical node and all of its virtual-node replicas.
    pub fn remove_node(&mut self, node: &str) {
        let _ = node;
        todo!()
    }

    /// Route `key` to the first node clockwise on the ring, or `None` if empty.
    pub fn get_node(&self, key: &str) -> Option<&str> {
        let _ = key;
        todo!()
    }

    /// Total number of virtual-node positions currently on the ring.
    pub fn vnode_count(&self) -> usize {
        self.ring.len()
    }
}
