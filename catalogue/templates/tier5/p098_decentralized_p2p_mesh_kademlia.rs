//! Project 98: Decentralized P2P Mesh & Kademlia DHT Network
//!
//! Pure-`std` Kademlia 256-bit XOR distance metric, k-bucket index calculation,
//! and bounded k-bucket routing table.

/// 256-bit Kademlia node identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub [u8; 32]);

/// Computes the big-endian XOR distance between two node IDs.
pub fn xor_distance(a: NodeId, b: NodeId) -> [u8; 32] {
    let _ = (a, b);
    todo!("XOR byte-by-byte")
}

/// Returns the k-bucket index (`0..256`) for `other` relative to `local`.
/// Bucket `0` is the closest (255 leading zero bits in XOR distance);
/// bucket `255` is the farthest (MSB differs). Returns `None` if `local == other`.
pub fn bucket_index(local: NodeId, other: NodeId) -> Option<usize> {
    let _ = (local, other);
    todo!("count leading zeros in xor_distance and map to 255 - lz")
}

/// Simplified Kademlia routing table holding up to `k` peers per bucket.
#[derive(Debug, Clone)]
pub struct RoutingTable {
    // local NodeId, bucket capacity k, and 256 k-buckets.
}

impl RoutingTable {
    pub fn new(local: NodeId, k: usize) -> Self {
        let _ = (local, k);
        todo!("initialize 256 empty k-buckets")
    }

    /// Inserts or promotes `peer` in its appropriate k-bucket.
    /// Ignores `local` itself. Standard Kademlia keeps existing live peers:
    /// if present, moves to tail (most-recently-seen) and returns `true`;
    /// if absent and bucket has space (`< k`), pushes to tail and returns `true`, else returns `false`.
    pub fn insert(&mut self, peer: NodeId) -> bool {
        let _ = peer;
        todo!("insert peer into bucket_index or promote existing")
    }

    /// Returns up to `count` known peers closest to `target` by XOR distance.
    pub fn closest(&self, target: NodeId, count: usize) -> Vec<NodeId> {
        let _ = (target, count);
        todo!("sort known peers by xor_distance to target and truncate")
    }
}
