//! Starter for sparse Merkle tree and membership proofs.
use std::collections::HashMap;

pub const DEFAULT_DEPTH: usize = 16;
pub fn hash_parts(parts: &[&[u8]]) -> [u8; 32] { todo!() }
pub fn leaf_hash(key: u32, value: &[u8]) -> [u8; 32] { todo!() }
pub fn internal_hash(left: [u8; 32], right: [u8; 32]) -> [u8; 32] { todo!() }
pub fn empty_leaf_hash() -> [u8; 32] { todo!() }

#[derive(Debug, Clone)]
pub struct SparseMerkleTree {
    pub depth: usize, pub leaves: HashMap<u32, Vec<u8>>,
    nodes: HashMap<(usize, u32), [u8; 32]>, zero_hashes: Vec<[u8; 32]>,
}
impl SparseMerkleTree {
    pub fn new(depth: usize) -> Self { todo!() }
    pub fn update(&mut self, key: u32, value: Vec<u8>) { todo!() }
    pub fn delete(&mut self, key: u32) { todo!() }
    pub fn get(&self, key: u32) -> Option<&Vec<u8>> { todo!() }
    pub fn root(&self) -> [u8; 32] { todo!() }
    pub fn prove(&self, key: u32) -> MembershipProof { todo!() }
}

#[derive(Debug, Clone)]
pub struct MembershipProof { pub key: u32, pub value: Option<Vec<u8>>, pub siblings: Vec<[u8; 32]> }
pub fn verify_proof(root: &[u8; 32], proof: &MembershipProof) -> bool { todo!() }
