//! Sparse Merkle tree over a fixed-depth key space with deterministic 256-bit
//! digests, inclusion proofs, non-inclusion proofs and tamper verification.

use std::collections::HashMap;

pub const DEFAULT_DEPTH: usize = 16;

/// Deterministic 256-bit digest (pedagogical four-lane hash; not a standard
/// cryptographic hash — replace with SHA-256/BLAKE3 in production).
pub fn hash_parts(parts: &[&[u8]]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for lane in 0..4usize {
        let mut h = 0xcbf29ce484222325u64 ^ ((lane as u64 + 1) * 0x9e3779b97f4a7c15);
        for part in parts {
            for &b in *part {
                h ^= b as u64 ^ (lane as u64);
                h = h.wrapping_mul(0x100000001b3);
            }
            h ^= 0xff;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51afd7ed558ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
        h ^= h >> 33;
        out[lane * 8..lane * 8 + 8].copy_from_slice(&h.to_le_bytes());
    }
    out
}

pub fn leaf_hash(key: u32, value: &[u8]) -> [u8; 32] {
    hash_parts(&[b"leaf", &key.to_le_bytes(), value])
}

pub fn internal_hash(left: [u8; 32], right: [u8; 32]) -> [u8; 32] {
    hash_parts(&[b"node", &left, &right])
}

pub fn empty_leaf_hash() -> [u8; 32] { hash_parts(&[b"empty-leaf"]) }

#[derive(Debug, Clone)]
pub struct SparseMerkleTree {
    pub depth: usize,
    pub leaves: HashMap<u32, Vec<u8>>,
    nodes: HashMap<(usize, u32), [u8; 32]>,
    zero_hashes: Vec<[u8; 32]>,
}

impl SparseMerkleTree {
    pub fn new(depth: usize) -> Self {
        assert!((1..=30).contains(&depth));
        let mut zero_hashes = Vec::with_capacity(depth + 1);
        zero_hashes.push(empty_leaf_hash());
        for lvl in 1..=depth {
            let prev = zero_hashes[lvl - 1];
            zero_hashes.push(internal_hash(prev, prev));
        }
        Self { depth, leaves: HashMap::new(), nodes: HashMap::new(), zero_hashes }
    }

    fn node_hash(&self, level: usize, prefix: u32) -> [u8; 32] {
        self.nodes.get(&(level, prefix)).copied().unwrap_or(self.zero_hashes[level])
    }

    fn set_path(&mut self, key: u32) {
        let leaf = match self.leaves.get(&key) {
            Some(v) => leaf_hash(key, v),
            None => self.zero_hashes[0],
        };
        self.nodes.insert((0, key), leaf);
        for level in 1..=self.depth {
            let prefix = key >> level;
            let child_prefix = key >> (level - 1);
            let sibling_prefix = child_prefix ^ 1;
            let child = self.node_hash(level - 1, child_prefix);
            let sibling = self.node_hash(level - 1, sibling_prefix);
            let parent = if (key >> (level - 1)) & 1 == 0 {
                internal_hash(child, sibling)
            } else {
                internal_hash(sibling, child)
            };
            self.nodes.insert((level, prefix), parent);
        }
    }

    pub fn update(&mut self, key: u32, value: Vec<u8>) {
        assert!((key as usize) < (1usize << self.depth), "key outside tree depth");
        self.leaves.insert(key, value);
        self.set_path(key);
    }

    pub fn delete(&mut self, key: u32) {
        assert!((key as usize) < (1usize << self.depth));
        if self.leaves.remove(&key).is_some() { self.set_path(key); }
    }

    pub fn get(&self, key: u32) -> Option<&Vec<u8>> { self.leaves.get(&key) }

    pub fn root(&self) -> [u8; 32] { self.node_hash(self.depth, 0) }

    pub fn prove(&self, key: u32) -> MembershipProof {
        assert!((key as usize) < (1usize << self.depth));
        let value = self.leaves.get(&key).cloned();
        let mut siblings = Vec::with_capacity(self.depth);
        for level in 0..self.depth {
            let sibling_prefix = (key >> level) ^ 1;
            siblings.push(self.node_hash(level, sibling_prefix));
        }
        MembershipProof { key, value, siblings }
    }
}

#[derive(Debug, Clone)]
pub struct MembershipProof { pub key: u32, pub value: Option<Vec<u8>>, pub siblings: Vec<[u8; 32]> }

pub fn verify_proof(root: &[u8; 32], proof: &MembershipProof) -> bool {
    if proof.siblings.len() > 30 || (proof.key as usize) >= (1usize << proof.siblings.len()) {
        return false;
    }
    let mut cur = match &proof.value {
        Some(v) => leaf_hash(proof.key, v),
        None => empty_leaf_hash(),
    };
    for (level, &sibling) in proof.siblings.iter().enumerate() {
        cur = if (proof.key >> level) & 1 == 0 {
            internal_hash(cur, sibling)
        } else {
            internal_hash(sibling, cur)
        };
    }
    &cur == root
}
