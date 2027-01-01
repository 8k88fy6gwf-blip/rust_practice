//! B+ tree index with leaf-linked range scans, recursive insert splits and
//! configurable maximum key capacity per page.

#[derive(Debug, Clone)]
struct Node {
    leaf: bool,
    keys: Vec<i64>,
    values: Vec<i64>,
    children: Vec<usize>,
    next: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct BPlusTree {
    max_keys: usize,
    nodes: Vec<Node>,
    root: usize,
    pub splits: usize,
}

impl BPlusTree {
    pub fn new() -> Self { Self::with_order(4) }
    pub fn with_order(max_keys: usize) -> Self {
        assert!(max_keys >= 3);
        Self { max_keys, nodes: vec![Node { leaf: true, keys: Vec::new(), values: Vec::new(), children: Vec::new(), next: None }], root: 0, splits: 0 }
    }
    pub fn page_count(&self) -> usize { self.nodes.len() }
    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut n = self.root;
        while !self.nodes[n].leaf { n = self.nodes[n].children[0]; h += 1; }
        h
    }
    fn leaf_index(&self, key: i64) -> usize {
        let mut n = self.root;
        while !self.nodes[n].leaf {
            let idx = self.nodes[n].keys.partition_point(|&k| k <= key);
            n = self.nodes[n].children[idx];
        }
        n
    }
    pub fn get(&self, key: i64) -> Option<i64> {
        let leaf = self.leaf_index(key);
        let node = &self.nodes[leaf];
        node.keys.binary_search(&key).ok().map(|i| node.values[i])
    }
    fn insert_rec(&mut self, node: usize, key: i64, value: i64) -> Option<(i64, usize)> {
        if self.nodes[node].leaf {
            match self.nodes[node].keys.binary_search(&key) {
                Ok(i) => { self.nodes[node].values[i] = value; return None; }
                Err(i) => {
                    self.nodes[node].keys.insert(i, key);
                    self.nodes[node].values.insert(i, value);
                }
            }
            if self.nodes[node].keys.len() <= self.max_keys { return None; }
            let total = self.nodes[node].keys.len();
            let mid = total / 2;
            let right_keys = self.nodes[node].keys.split_off(mid);
            let right_values = self.nodes[node].values.split_off(mid);
            let old_next = self.nodes[node].next;
            let right = self.nodes.len();
            self.nodes.push(Node { leaf: true, keys: right_keys.clone(), values: right_values, children: Vec::new(), next: old_next });
            self.nodes[node].next = Some(right);
            self.splits += 1;
            return Some((right_keys[0], right));
        }
        let child_idx = self.nodes[node].keys.partition_point(|&k| k <= key);
        let child = self.nodes[node].children[child_idx];
        if let Some((sep, right_child)) = self.insert_rec(child, key, value) {
            self.nodes[node].keys.insert(child_idx, sep);
            self.nodes[node].children.insert(child_idx + 1, right_child);
            if self.nodes[node].keys.len() > self.max_keys {
                let mid = self.nodes[node].keys.len() / 2;
                let promote = self.nodes[node].keys[mid];
                let right_keys = self.nodes[node].keys.split_off(mid + 1);
                self.nodes[node].keys.truncate(mid);
                let right_children = self.nodes[node].children.split_off(mid + 1);
                let right = self.nodes.len();
                self.nodes.push(Node { leaf: false, keys: right_keys, values: Vec::new(), children: right_children, next: None });
                self.splits += 1;
                return Some((promote, right));
            }
        }
        None
    }
    pub fn insert(&mut self, key: i64, value: i64) {
        if let Some((sep, right)) = self.insert_rec(self.root, key, value) {
            let old_root = self.root;
            let new_root = self.nodes.len();
            self.nodes.push(Node { leaf: false, keys: vec![sep], values: Vec::new(), children: vec![old_root, right], next: None });
            self.root = new_root;
        }
    }
    pub fn range(&self, start: i64, end: i64) -> Vec<(i64, i64)> {
        if start >= end { return Vec::new(); }
        let mut node_idx = self.leaf_index(start);
        let mut out = Vec::new();
        loop {
            let node = &self.nodes[node_idx];
            for (k, v) in node.keys.iter().zip(&node.values) {
                if *k >= start && *k < end { out.push((*k, *v)); }
                if *k >= end { return out; }
            }
            match node.next {
                Some(next) => node_idx = next,
                None => break,
            }
        }
        out
    }
    pub fn all_pairs(&self) -> Vec<(i64, i64)> {
        let mut node_idx = self.root;
        while !self.nodes[node_idx].leaf { node_idx = self.nodes[node_idx].children[0]; }
        let mut out = Vec::new();
        loop {
            let node = &self.nodes[node_idx];
            for (k, v) in node.keys.iter().zip(&node.values) { out.push((*k, *v)); }
            match node.next { Some(next) => node_idx = next, None => break }
        }
        out
    }
}
impl Default for BPlusTree { fn default() -> Self { Self::new() } }


#[cfg(test)]
mod tests {
    use super::*;
use std::collections::BTreeMap;

#[test]
fn inserts_and_queries_match_btreemap() {
    let mut tree = BPlusTree::with_order(4);
    let mut map = BTreeMap::new();
    let mut x = 7u64;
    for i in 0..400 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let k = ((x >> 33) % 150) as i64 - 75;
        tree.insert(k, i as i64);
        map.insert(k, i as i64);
    }
    assert!(tree.splits > 10);
    assert!(tree.page_count() > 20);
    assert!(tree.height() >= 2);
    for &k in map.keys() { assert_eq!(tree.get(k), map.get(&k).copied()); }
    assert_eq!(tree.all_pairs(), map.into_iter().collect::<Vec<_>>());
}

#[test]
fn range_scans_span_leaves() {
    let mut tree = BPlusTree::with_order(3);
    for i in (0..100).rev() { tree.insert(i, i * i); }
    let r = tree.range(10, 25);
    assert_eq!(r.len(), 15);
    assert_eq!(r.first(), Some(&(10, 100)));
    assert_eq!(r.last(), Some(&(24, 576)));
    assert!(r.windows(2).all(|w| w[0].0 < w[1].0));
    assert!(tree.range(50, 50).is_empty());
    assert!(tree.range(100, 200).is_empty());
}

#[test]
fn duplicate_keys_update_values_and_empty_tree() {
    let mut tree = BPlusTree::new();
    assert_eq!(tree.get(1), None);
    tree.insert(1, 10);
    tree.insert(1, 20);
    assert_eq!(tree.get(1), Some(20));
    assert_eq!(tree.all_pairs(), vec![(1, 20)]);
    assert_eq!(tree.height(), 1);
}

}
