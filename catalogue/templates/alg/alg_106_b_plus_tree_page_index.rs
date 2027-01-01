//! Starter for a B+ tree page index.

#[derive(Debug, Clone)]
pub struct BPlusTree { max_keys: usize, nodes: Vec<()>, root: usize, pub splits: usize }
impl BPlusTree {
    pub fn new() -> Self { todo!() }
    pub fn with_order(max_keys: usize) -> Self { todo!() }
    pub fn page_count(&self) -> usize { todo!() }
    pub fn height(&self) -> usize { todo!() }
    pub fn get(&self, key: i64) -> Option<i64> { todo!() }
    pub fn insert(&mut self, key: i64, value: i64) { todo!() }
    pub fn range(&self, start: i64, end: i64) -> Vec<(i64, i64)> { todo!() }
    pub fn all_pairs(&self) -> Vec<(i64, i64)> { todo!() }
}
