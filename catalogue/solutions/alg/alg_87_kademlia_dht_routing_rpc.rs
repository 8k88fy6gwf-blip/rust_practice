//! Kademlia distributed hash table simulation: 64-bit XOR-distance IDs,
//! k-buckets, iterative FIND_NODE/FIND_VALUE lookups and STORE replication.

use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct KadNode {
    pub id: u64,
    pub k: usize,
    pub buckets: Vec<Vec<u64>>,
    pub store: BTreeMap<u64, String>,
}

impl KadNode {
    pub fn new(id: u64, k: usize) -> Self {
        Self { id, k: k.max(1), buckets: vec![Vec::new(); 64], store: BTreeMap::new() }
    }
    pub fn bucket_index(&self, peer: u64) -> usize {
        let x = self.id ^ peer;
        if x == 0 { 0 } else { (x.leading_zeros() as usize).min(63) }
    }
    pub fn insert_peer(&mut self, peer: u64) -> bool {
        if peer == self.id { return false; }
        for b in &self.buckets { if b.contains(&peer) { return false; } }
        let idx = self.bucket_index(peer);
        if self.buckets[idx].len() < self.k {
            self.buckets[idx].push(peer);
            return true;
        }
        // Replace the farthest entry if the new peer is closer to self.
        let (far_pos, far_dist) = self.buckets[idx].iter().enumerate()
            .map(|(i, &p)| (i, self.id ^ p)).max_by_key(|x| x.1).unwrap();
        let new_dist = self.id ^ peer;
        if new_dist < far_dist {
            self.buckets[idx][far_pos] = peer;
            return true;
        }
        false
    }
    pub fn refresh(&mut self, peers: &[u64]) -> usize {
        let mut added = 0;
        for p in peers.iter().rev() { if self.insert_peer(*p) { added += 1; } }
        added
    }
    pub fn peers(&self) -> Vec<u64> { self.buckets.iter().flatten().copied().collect() }
    pub fn closest(&self, target: u64, count: usize) -> Vec<u64> {
        let mut all = self.peers();
        all.sort_by_key(|&id| id ^ target);
        all.truncate(count);
        all
    }
    pub fn bucket_sizes(&self) -> Vec<usize> { self.buckets.iter().map(|b| b.len()).collect() }
}

#[derive(Debug, Clone)]
pub struct RpcState { pub queried: usize, pub response: bool, pub value: Option<String> }

#[derive(Debug, Clone)]
pub struct KadNetwork {
    pub nodes: Vec<KadNode>,
    pub id_to_index: HashMap<u64, usize>,
    pub k: usize,
    pub alpha: usize,
}

impl KadNetwork {
    pub fn new(ids: &[u64], k: usize) -> Self {
        assert!(!ids.is_empty());
        let mut nodes: Vec<KadNode> = ids.iter().map(|&id| KadNode::new(id, k)).collect();
        for i in 0..nodes.len() {
            for j in 0..nodes.len() {
                if i != j { nodes[i].insert_peer(ids[j]); }
            }
        }
        let id_to_index = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        Self { nodes, id_to_index, k, alpha: 3 }
    }

    pub fn node(&self, id: u64) -> Option<&KadNode> {
        self.id_to_index.get(&id).map(|&i| &self.nodes[i])
    }

    fn find_value_or_nodes(&self, origin: u64, key: u64, want_value: bool) -> (Option<String>, Vec<u64>, usize) {
        let mut shortlist: BTreeMap<u64, u64> = BTreeMap::new();
        let mut queried: HashSet<u64> = HashSet::new();
        if let Some(origin_node) = self.node(origin) {
            for p in origin_node.closest(key, self.k) {
                shortlist.insert(p ^ key, p);
            }
        }
        shortlist.entry(origin ^ key).or_insert(origin);
        let mut queries = 0usize;
        loop {
            let candidates: Vec<u64> = shortlist.values().copied()
                .filter(|id| !queried.contains(id))
                .take(self.alpha).collect();
            if candidates.is_empty() { break; }
            for candidate in candidates {
                queried.insert(candidate);
                queries += 1;
                if let Some(node) = self.node(candidate) {
                    if want_value {
                        if let Some(v) = node.store.get(&key) {
                            return (Some(v.clone()), Vec::new(), queries);
                        }
                    }
                    for p in node.closest(key, self.k) {
                        shortlist.entry(p ^ key).or_insert(p);
                    }
                }
            }
        }
        let mut ids: Vec<u64> = shortlist.values().copied().collect();
        ids.sort_by_key(|&id| id ^ key);
        ids.truncate(self.k);
        (None, ids, queries)
    }

    pub fn lookup_nodes(&self, origin: u64, key: u64) -> Vec<u64> {
        self.find_value_or_nodes(origin, key, false).1
    }

    pub fn store(&mut self, origin: u64, key: u64, value: String) -> usize {
        let (_, closest, _) = self.find_value_or_nodes(origin, key, false);
        let mut count = 0;
        for id in closest {
            if let Some(&idx) = self.id_to_index.get(&id) {
                self.nodes[idx].store.insert(key, value.clone());
                count += 1;
            }
        }
        count
    }

    pub fn get(&self, origin: u64, key: u64) -> Option<String> {
        let (value, _, _) = self.find_value_or_nodes(origin, key, true);
        value
    }

    pub fn find_value_rpc(&self, origin: u64, key: u64) -> RpcState {
        let (value, _, queries) = self.find_value_or_nodes(origin, key, true);
        RpcState { queried: queries, response: value.is_some(), value }
    }

    pub fn replicas_of(&self, key: u64) -> Vec<u64> {
        let mut ids: Vec<u64> = self.nodes.iter().filter(|n| n.store.contains_key(&key)).map(|n| n.id).collect();
        ids.sort_unstable();
        ids
    }
}
