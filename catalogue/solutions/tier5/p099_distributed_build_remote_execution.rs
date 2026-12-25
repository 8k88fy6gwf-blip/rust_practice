//! Project 99: Distributed Build & Remote Execution System
//!
//! Pure-`std` domain-separated Merkle tree digest builder modeling Bazel/Buck2
//! content-addressed action and input-tree hashing.

/// Fixed 64-bit deterministic content digest.
pub type Digest = u64;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv1a_update(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// Hashes raw leaf bytes with a domain-separation tag (`0x00`).
pub fn hash_leaf(data: &[u8]) -> Digest {
    let h = fnv1a_update(FNV_OFFSET, &[0x00]);
    fnv1a_update(h, data)
}

/// Combines two child digests with a domain-separation tag (`0x01`).
pub fn hash_node(left: Digest, right: Digest) -> Digest {
    let h = fnv1a_update(FNV_OFFSET, &[0x01]);
    let h = fnv1a_update(h, &left.to_be_bytes());
    fnv1a_update(h, &right.to_be_bytes())
}

/// Computes the Merkle root digest over `leaves` (duplicating the last node on odd levels).
/// Returns `hash_leaf(&[])` for an empty slice.
pub fn merkle_root(leaves: &[&[u8]]) -> Digest {
    if leaves.is_empty() {
        return hash_leaf(&[]);
    }
    let mut level: Vec<Digest> = leaves.iter().map(|l| hash_leaf(l)).collect();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for chunk in level.chunks(2) {
            let left = chunk[0];
            let right = if chunk.len() == 2 { chunk[1] } else { chunk[0] };
            next.push(hash_node(left, right));
        }
        level = next;
    }
    level[0]
}

/// Computes an inclusion proof as sibling `(sibling_digest, sibling_is_left)` pairs
/// from leaf `index` up to the root. Returns `None` if `index >= leaves.len()`.
pub fn merkle_proof(leaves: &[&[u8]], mut index: usize) -> Option<Vec<(Digest, bool)>> {
    if index >= leaves.len() {
        return None;
    }
    let mut level: Vec<Digest> = leaves.iter().map(|l| hash_leaf(l)).collect();
    let mut proof = Vec::new();
    while level.len() > 1 {
        let is_right = (index & 1) == 1;
        let sibling_idx = if is_right {
            index - 1
        } else if index + 1 < level.len() {
            index + 1
        } else {
            index
        };
        proof.push((level[sibling_idx], is_right));

        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for chunk in level.chunks(2) {
            let left = chunk[0];
            let right = if chunk.len() == 2 { chunk[1] } else { chunk[0] };
            next.push(hash_node(left, right));
        }
        level = next;
        index /= 2;
    }
    Some(proof)
}

/// Verifies that `leaf` with `proof` hashes to `expected_root`.
pub fn verify_proof(leaf: &[u8], proof: &[(Digest, bool)], expected_root: Digest) -> bool {
    let mut acc = hash_leaf(leaf);
    for &(sibling, sibling_is_left) in proof {
        acc = if sibling_is_left {
            hash_node(sibling, acc)
        } else {
            hash_node(acc, sibling)
        };
    }
    acc == expected_root
}
