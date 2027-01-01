//! Starter for the Kademlia DHT routing and RPC simulation.
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct KadNode {
    pub id: u64, pub k: usize, pub buckets: Vec<Vec<u64>>, pub store: BTreeMap<u64, String>,
}
impl KadNode {
    pub fn new(id: u64, k: usize) -> Self { todo!() }
    pub fn bucket_index(&self, peer: u64) -> usize { todo!() }
    pub fn insert_peer(&mut self, peer: u64) -> bool { todo!() }
    pub fn refresh(&mut self, peers: &[u64]) -> usize { todo!() }
    pub fn peers(&self) -> Vec<u64> { todo!() }
    pub fn closest(&self, target: u64, count: usize) -> Vec<u64> { todo!() }
    pub fn bucket_sizes(&self) -> Vec<usize> { todo!() }
}

#[derive(Debug, Clone)]
pub struct RpcState { pub queried: usize, pub response: bool, pub value: Option<String> }

#[derive(Debug, Clone)]
pub struct KadNetwork {
    pub nodes: Vec<KadNode>, pub id_to_index: HashMap<u64, usize>, pub k: usize, pub alpha: usize,
}
impl KadNetwork {
    pub fn new(ids: &[u64], k: usize) -> Self { todo!() }
    pub fn node(&self, id: u64) -> Option<&KadNode> { todo!() }
    pub fn lookup_nodes(&self, origin: u64, key: u64) -> Vec<u64> { todo!() }
    pub fn store(&mut self, origin: u64, key: u64, value: String) -> usize { todo!() }
    pub fn get(&self, origin: u64, key: u64) -> Option<String> { todo!() }
    pub fn find_value_rpc(&self, origin: u64, key: u64) -> RpcState { todo!() }
    pub fn replicas_of(&self, key: u64) -> Vec<u64> { todo!() }
}
