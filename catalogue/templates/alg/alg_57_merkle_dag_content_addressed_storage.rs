//! Starter for Merkle DAG content-addressed storage.
use std::collections::HashMap;

pub fn sha256(data: &[u8]) -> [u8; 32] { todo!() }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DagNode { pub data: Vec<u8>, pub children: Vec<[u8; 32]> }

#[derive(Debug, Clone, Default)]
pub struct MerkleStore { pub nodes: HashMap<[u8; 32], DagNode> }

impl MerkleStore {
    pub fn new() -> Self { todo!() }
    pub fn put_block(&mut self, data: &[u8]) -> [u8; 32] { todo!() }
    pub fn put_node(&mut self, data: Vec<u8>, children: Vec<[u8; 32]>) -> [u8; 32] { todo!() }
    pub fn get(&self, hash: &[u8; 32]) -> Option<&DagNode> { todo!() }
    pub fn build_dag(&mut self, data: &[u8], chunk_size: usize) -> [u8; 32] { todo!() }
    pub fn verify_and_read(&self, root: &[u8; 32]) -> Option<Vec<u8>> { todo!() }
    pub fn tamper(&mut self, hash: &[u8; 32]) -> bool { todo!() }
}
