//! Project 98: Decentralized P2P Mesh & Kademlia DHT Network
//!
//! Pure-`std` Kademlia 256-bit XOR distance metric, k-bucket index calculation,
//! and bounded k-bucket routing table.

/// 256-bit Kademlia node identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub [u8; 32]);

/// Computes the big-endian XOR distance between two node IDs.
pub fn xor_distance(a: NodeId, b: NodeId) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = a.0[i] ^ b.0[i];
    }
    out
}

/// Returns the k-bucket index (`0..256`) for `other` relative to `local`.
/// Bucket `0` is the closest (255 leading zero bits in XOR distance);
/// bucket `255` is the farthest (MSB differs). Returns `None` if `local == other`.
pub fn bucket_index(local: NodeId, other: NodeId) -> Option<usize> {
    let dist = xor_distance(local, other);
    let mut leading_zeros = 0usize;
    for byte in dist {
        if byte == 0 {
            leading_zeros += 8;
        } else {
            leading_zeros += byte.leading_zeros() as usize;
            return Some(255 - leading_zeros);
        }
    }
    None
}

/// Simplified Kademlia routing table holding up to `k` peers per bucket.
#[derive(Debug, Clone)]
pub struct RoutingTable {
    local: NodeId,
    k: usize,
    buckets: Vec<Vec<NodeId>>,
}

impl RoutingTable {
    pub fn new(local: NodeId, k: usize) -> Self {
        Self {
            local,
            k,
            buckets: vec![Vec::new(); 256],
        }
    }

    /// Inserts or promotes `peer` in its appropriate k-bucket.
    /// Ignores `local` itself. Standard Kademlia keeps existing live peers:
    /// if present, moves to tail (most-recently-seen) and returns `true`;
    /// if absent and bucket has space (`< k`), pushes to tail and returns `true`, else returns `false`.
    pub fn insert(&mut self, peer: NodeId) -> bool {
        let Some(idx) = bucket_index(self.local, peer) else {
            return false;
        };
        let bucket = &mut self.buckets[idx];
        if let Some(pos) = bucket.iter().position(|&p| p == peer) {
            let p = bucket.remove(pos);
            bucket.push(p);
            return true;
        }
        if bucket.len() < self.k {
            bucket.push(peer);
            return true;
        }
        false
    }

    /// Returns up to `count` known peers closest to `target` by XOR distance.
    pub fn closest(&self, target: NodeId, count: usize) -> Vec<NodeId> {
        let mut peers: Vec<NodeId> = self.buckets.iter().flatten().copied().collect();
        peers.sort_by_key(|&p| xor_distance(p, target));
        peers.truncate(count);
        peers
    }
}
