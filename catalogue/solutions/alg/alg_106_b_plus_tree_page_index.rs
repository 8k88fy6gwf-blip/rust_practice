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
