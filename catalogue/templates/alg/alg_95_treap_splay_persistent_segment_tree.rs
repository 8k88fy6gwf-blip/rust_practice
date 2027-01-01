//! Starter for treap, splay tree, and persistent segment tree.

#[derive(Debug, Clone, Default)]
pub struct Treap { nodes: Vec<()>, root: Option<usize> }
impl Treap {
    pub fn new() -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn insert(&mut self, key: i64) -> bool { todo!() }
    pub fn remove(&mut self, key: i64) -> bool { todo!() }
    pub fn contains(&self, key: i64) -> bool { todo!() }
    pub fn kth(&self, k: usize) -> Option<i64> { todo!() }
    pub fn range_sum(&self, lo: i64, hi: i64) -> i64 { todo!() }
    pub fn inorder(&self) -> Vec<i64> { todo!() }
}

#[derive(Debug, Clone, Default)]
pub struct SplayTree { nodes: Vec<()>, root: Option<usize>, pub rotations: usize }
impl SplayTree {
    pub fn new() -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn insert(&mut self, key: i64) -> bool { todo!() }
    pub fn contains(&mut self, key: i64) -> bool { todo!() }
    pub fn remove(&mut self, key: i64) -> bool { todo!() }
    pub fn inorder(&self) -> Vec<i64> { todo!() }
}

#[derive(Debug, Clone)]
pub struct PersistentSegTree { pub n: usize, nodes: Vec<(usize, usize, i64)> }
impl PersistentSegTree {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn zero_root(&self) -> usize { todo!() }
    pub fn update(&mut self, prev_root: usize, pos: usize, delta: i64) -> usize { todo!() }
    pub fn range_sum(&self, root: usize, ql: usize, qr: usize) -> i64 { todo!() }
    pub fn point(&self, root: usize, pos: usize) -> i64 { todo!() }
}
