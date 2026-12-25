//! ALG-24: Consistent Hashing, Jump Hash & Maglev.
//!
//! Pure-`std` implementations of Google's O(ln n) Jump Consistent Hash and
//! Karger's virtual-node consistent hash ring (`BTreeMap`).

use std::collections::BTreeMap;

/// Compute the bucket index in `0..num_buckets` using Google's Jump Consistent Hash.
///
/// Panics if `num_buckets == 0`.
pub fn jump_consistent_hash(mut key: u64, num_buckets: i32) -> i32 {
    assert!(num_buckets > 0, "num_buckets must be positive");
    let mut b: i64 = -1;
    let mut j: i64 = 0;
    while j < num_buckets as i64 {
        b = j;
        key = key.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(1);
        let denom = ((key >> 33) + 1) as f64;
        j = ((b + 1) as f64 * (f64::from(1u32 << 31) / denom)) as i64;
    }
    b as i32
}

/// Deterministic SplitMix64-style FNV-1a mixer for stable ring positions.
fn hash_bytes(bytes: &[u8], replica: usize) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^= replica as u64;
    h = h.wrapping_mul(0x0100_0000_01b3);
    // SplitMix64 finalizer for strong avalanche
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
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
        for i in 0..self.vnodes {
            let pos = hash_bytes(node.as_bytes(), i);
            self.ring.insert(pos, node.to_string());
        }
    }

    /// Remove a physical node and all of its virtual-node replicas.
    pub fn remove_node(&mut self, node: &str) {
        for i in 0..self.vnodes {
            let pos = hash_bytes(node.as_bytes(), i);
            if self.ring.get(&pos).map(|s| s.as_str()) == Some(node) {
                self.ring.remove(&pos);
            }
        }
    }

    /// Route `key` to the first node clockwise on the ring, or `None` if empty.
    pub fn get_node(&self, key: &str) -> Option<&str> {
        if self.ring.is_empty() {
            return None;
        }
        let pos = hash_bytes(key.as_bytes(), usize::MAX);
        self.ring
            .range(pos..)
            .next()
            .or_else(|| self.ring.iter().next())
            .map(|(_, node)| node.as_str())
    }

    /// Total number of virtual-node positions currently on the ring.
    pub fn vnode_count(&self) -> usize {
        self.ring.len()
    }
}
