//! Randomized treap, bottom-up splay tree, and versioned persistent segment tree.

#[derive(Debug, Clone)]
struct TNode { key: i64, prio: u64, left: Option<usize>, right: Option<usize>, size: usize }

#[derive(Debug, Clone, Default)]
pub struct Treap { nodes: Vec<TNode>, root: Option<usize> }

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

impl Treap {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.size(self.root) }
    pub fn is_empty(&self) -> bool { self.root.is_none() }
    fn size(&self, n: Option<usize>) -> usize { n.map_or(0, |i| self.nodes[i].size) }
    fn update(&mut self, i: usize) {
        let l = self.size(self.nodes[i].left);
        let r = self.size(self.nodes[i].right);
        self.nodes[i].size = 1 + l + r;
    }
    fn split(&mut self, root: Option<usize>, key: i64) -> (Option<usize>, Option<usize>) {
        match root {
            None => (None, None),
            Some(u) => {
                if self.nodes[u].key < key {
                    let right = self.nodes[u].right;
                    let (a, b) = self.split(right, key);
                    self.nodes[u].right = a;
                    self.update(u);
                    (Some(u), b)
                } else {
                    let left = self.nodes[u].left;
                    let (a, b) = self.split(left, key);
                    self.nodes[u].left = b;
                    self.update(u);
                    (a, Some(u))
                }
            }
        }
    }
    fn merge(&mut self, a: Option<usize>, b: Option<usize>) -> Option<usize> {
        match (a, b) {
            (None, x) | (x, None) => x,
            (Some(x), Some(y)) => {
                if self.nodes[x].prio > self.nodes[y].prio {
                    let r = self.nodes[x].right;
                    let m = self.merge(r, Some(y));
                    self.nodes[x].right = m;
                    self.update(x);
                    Some(x)
                } else {
                    let l = self.nodes[y].left;
                    let m = self.merge(Some(x), l);
                    self.nodes[y].left = m;
                    self.update(y);
                    Some(y)
                }
            }
        }
    }
    pub fn insert(&mut self, key: i64) -> bool {
        if self.contains(key) { return false; }
        let prio = mix(key as u64 ^ 0x1234);
        let (a, b) = self.split(self.root, key);
        let idx = self.nodes.len();
        self.nodes.push(TNode { key, prio, left: None, right: None, size: 1 });
        let m = self.merge(a, Some(idx));
        self.root = self.merge(m, b);
        true
    }
    pub fn remove(&mut self, key: i64) -> bool {
        if !self.contains(key) { return false; }
        let (a, bc) = self.split(self.root, key);
        let (_, c) = self.split(bc, key + 1);
        self.root = self.merge(a, c);
        true
    }
    pub fn contains(&self, key: i64) -> bool {
        let mut cur = self.root;
        while let Some(i) = cur {
            let n = &self.nodes[i];
            if key == n.key { return true; }
            cur = if key < n.key { n.left } else { n.right };
        }
        false
    }
    pub fn kth(&self, k: usize) -> Option<i64> {
        let mut cur = self.root;
        let mut k = k;
        while let Some(i) = cur {
            let n = &self.nodes[i];
            let ls = self.size(n.left);
            if k < ls { cur = n.left; }
            else if k == ls { return Some(n.key); }
            else { k -= ls + 1; cur = n.right; }
        }
        None
    }
    fn prefix_sum(&self, cur: Option<usize>, key: i64) -> i64 {
        match cur {
            None => 0,
            Some(i) => {
                let n = &self.nodes[i];
                if n.key >= key { self.prefix_sum(n.left, key) }
                else { n.key + self.prefix_sum(n.left, key) + self.prefix_sum(n.right, key) }
            }
        }
    }
    pub fn range_sum(&self, lo: i64, hi: i64) -> i64 {
        if lo >= hi { 0 } else { self.prefix_sum(self.root, hi) - self.prefix_sum(self.root, lo) }
    }
    pub fn inorder(&self) -> Vec<i64> {
        fn rec(nodes: &[TNode], n: Option<usize>, out: &mut Vec<i64>) {
            if let Some(i) = n {
                rec(nodes, nodes[i].left, out);
                out.push(nodes[i].key);
                rec(nodes, nodes[i].right, out);
            }
        }
        let mut out = Vec::new();
        rec(&self.nodes, self.root, &mut out);
        out
    }
}

#[derive(Debug, Clone)]
struct SplayNode { key: i64, left: Option<usize>, right: Option<usize>, parent: Option<usize> }

#[derive(Debug, Clone, Default)]
pub struct SplayTree { nodes: Vec<SplayNode>, root: Option<usize>, pub rotations: usize, count: usize }

impl SplayTree {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.root.is_none() }
    fn rotate(&mut self, x: usize) {
        let p = self.nodes[x].parent.unwrap();
        let g = self.nodes[p].parent;
        let is_left = self.nodes[p].left == Some(x);
        if is_left {
            let b = self.nodes[x].right;
            self.nodes[p].left = b;
            if let Some(b) = b { self.nodes[b].parent = Some(p); }
            self.nodes[x].right = Some(p);
        } else {
            let b = self.nodes[x].left;
            self.nodes[p].right = b;
            if let Some(b) = b { self.nodes[b].parent = Some(p); }
            self.nodes[x].left = Some(p);
        }
        self.nodes[p].parent = Some(x);
        self.nodes[x].parent = g;
        if let Some(g) = g {
            if self.nodes[g].left == Some(p) { self.nodes[g].left = Some(x); }
            else if self.nodes[g].right == Some(p) { self.nodes[g].right = Some(x); }
        }
        self.rotations += 1;
    }
    fn splay(&mut self, x: usize) {
        while let Some(p) = self.nodes[x].parent {
            if let Some(g) = self.nodes[p].parent {
                let zigzig = (self.nodes[p].left == Some(x)) == (self.nodes[g].left == Some(p));
                if zigzig { self.rotate(p); } else { self.rotate(x); }
            }
            self.rotate(x);
        }
        self.root = Some(x);
    }
    pub fn insert(&mut self, key: i64) -> bool {
        let mut cur = self.root;
        let mut parent = None;
        while let Some(i) = cur {
            if key == self.nodes[i].key { self.splay(i); return false; }
            parent = Some(i);
            cur = if key < self.nodes[i].key { self.nodes[i].left } else { self.nodes[i].right };
        }
        let idx = self.nodes.len();
        self.nodes.push(SplayNode { key, left: None, right: None, parent });
        self.count += 1;
        if let Some(p) = parent {
            if key < self.nodes[p].key { self.nodes[p].left = Some(idx); }
            else { self.nodes[p].right = Some(idx); }
        }
        self.splay(idx);
        true
    }
    pub fn contains(&mut self, key: i64) -> bool {
        let mut cur = self.root;
        while let Some(i) = cur {
            if key == self.nodes[i].key { self.splay(i); return true; }
            cur = if key < self.nodes[i].key { self.nodes[i].left } else { self.nodes[i].right };
        }
        false
    }
    pub fn remove(&mut self, key: i64) -> bool {
        if !self.contains(key) { return false; }
        let x = self.root.unwrap();
        let left = self.nodes[x].left;
        let right = self.nodes[x].right;
        if let Some(l) = left { self.nodes[l].parent = None; }
        if let Some(r) = right { self.nodes[r].parent = None; }
        if let Some(l) = left {
            self.root = Some(l);
            let mut m = l;
            while let Some(r) = self.nodes[m].right { m = r; }
            self.splay(m);
            self.nodes[m].right = right;
            if let Some(r) = right { self.nodes[r].parent = Some(m); }
        } else {
            self.root = right;
        }
        self.count -= 1;
        let _ = x;
        true
    }
    pub fn inorder(&self) -> Vec<i64> {
        fn rec(nodes: &[SplayNode], n: Option<usize>, out: &mut Vec<i64>) {
            if let Some(i) = n {
                rec(nodes, nodes[i].left, out);
                out.push(nodes[i].key);
                rec(nodes, nodes[i].right, out);
            }
        }
        let mut out = Vec::new();
        rec(&self.nodes, self.root, &mut out);
        out
    }
}

#[derive(Debug, Clone, Copy)]
struct PNode { left: usize, right: usize, sum: i64 }

#[derive(Debug, Clone)]
pub struct PersistentSegTree { pub n: usize, nodes: Vec<PNode> }

impl PersistentSegTree {
    pub fn new(n: usize) -> Self {
        assert!(n > 0);
        Self { n, nodes: vec![PNode { left: 0, right: 0, sum: 0 }] }
    }
    pub fn zero_root(&self) -> usize { 0 }
    fn update_rec(&mut self, prev: usize, l: usize, r: usize, pos: usize, delta: i64) -> usize {
        let (pl, pr) = (self.nodes[prev].left, self.nodes[prev].right);
        if r - l == 1 {
            let sum = self.nodes[prev].sum + delta;
            self.nodes.push(PNode { left: 0, right: 0, sum });
            return self.nodes.len() - 1;
        }
        let mid = (l + r) / 2;
        let (left, right, sum);
        if pos < mid {
            let nl = self.update_rec(pl, l, mid, pos, delta);
            left = nl; right = pr;
            sum = self.nodes[nl].sum + self.nodes[pr].sum;
        } else {
            let nr = self.update_rec(pr, mid, r, pos, delta);
            left = pl; right = nr;
            sum = self.nodes[pl].sum + self.nodes[nr].sum;
        }
        self.nodes.push(PNode { left, right, sum });
        self.nodes.len() - 1
    }
    pub fn update(&mut self, prev_root: usize, pos: usize, delta: i64) -> usize {
        assert!(pos < self.n);
        self.update_rec(prev_root, 0, self.n, pos, delta)
    }
    fn query_rec(&self, node: usize, l: usize, r: usize, ql: usize, qr: usize) -> i64 {
        if node == 0 || qr <= l || r <= ql { return 0; }
        if ql <= l && r <= qr { return self.nodes[node].sum; }
        let mid = (l + r) / 2;
        self.query_rec(self.nodes[node].left, l, mid, ql, qr)
            + self.query_rec(self.nodes[node].right, mid, r, ql, qr)
    }
    pub fn range_sum(&self, root: usize, ql: usize, qr: usize) -> i64 {
        if ql >= qr || qr > self.n { return 0; }
        self.query_rec(root, 0, self.n, ql, qr)
    }
    pub fn point(&self, root: usize, pos: usize) -> i64 { self.range_sum(root, pos, pos + 1) }
}
