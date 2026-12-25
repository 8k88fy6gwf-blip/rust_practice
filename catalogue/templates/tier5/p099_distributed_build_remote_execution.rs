//! Project 99: Distributed Build & Remote Execution System
//!
//! Pure-`std` domain-separated Merkle tree digest builder modeling Bazel/Buck2
//! content-addressed action and input-tree hashing.

/// Fixed 64-bit deterministic content digest.
pub type Digest = u64;

/// Hashes raw leaf bytes with a domain-separation tag (`0x00`).
pub fn hash_leaf(data: &[u8]) -> Digest {
    let _ = data;
    todo!("compute domain-separated FNV-1a 64-bit hash of leaf")
}

/// Combines two child digests with a domain-separation tag (`0x01`).
pub fn hash_node(left: Digest, right: Digest) -> Digest {
    let _ = (left, right);
    todo!("compute domain-separated FNV-1a 64-bit hash of (left || right)")
}

/// Computes the Merkle root digest over `leaves` (duplicating the last node on odd levels).
/// Returns `hash_leaf(&[])` for an empty slice.
pub fn merkle_root(leaves: &[&[u8]]) -> Digest {
    let _ = leaves;
    todo!("build Merkle tree bottom-up until a single root digest remains")
}

/// Computes an inclusion proof as sibling `(sibling_digest, sibling_is_left)` pairs
/// from leaf `index` up to the root. Returns `None` if `index >= leaves.len()`.
pub fn merkle_proof(leaves: &[&[u8]], index: usize) -> Option<Vec<(Digest, bool)>> {
    let _ = (leaves, index);
    todo!("record sibling digests along path from leaf to root")
}

/// Verifies that `leaf` with `proof` hashes to `expected_root`.
pub fn verify_proof(leaf: &[u8], proof: &[(Digest, bool)], expected_root: Digest) -> bool {
    let _ = (leaf, proof, expected_root);
    todo!("fold hash_node along proof path and compare to expected_root")
}
