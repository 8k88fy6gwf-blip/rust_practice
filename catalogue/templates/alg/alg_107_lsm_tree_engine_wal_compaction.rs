//! Starter for an LSM-tree storage engine with bloom filters and compaction.
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct BloomFilter { bits: Vec<u64>, k: usize }
impl BloomFilter {
    pub fn new(expected_items: usize) -> Self { todo!() }
    pub fn insert(&mut self, key: i64) { todo!() }
    pub fn might_contain(&self, key: i64) -> bool { todo!() }
}
#[derive(Debug, Clone)]
pub struct SsTable { pub entries: Vec<(i64, Option<i64>)>, bloom: BloomFilter }
impl SsTable {
    pub fn new(entries: Vec<(i64, Option<i64>)>) -> Self { todo!() }
    pub fn get(&self, key: i64) -> Option<Option<i64>> { todo!() }
}
#[derive(Debug, Clone)]
pub struct LsmEngine { pub memtable: BTreeMap<i64, Option<i64>>, pub memtable_limit: usize, pub runs: Vec<SsTable>, pub flushes: usize, pub compactions: usize }
impl LsmEngine {
    pub fn new(memtable_limit: usize) -> Self { todo!() }
    pub fn put(&mut self, key: i64, value: i64) { todo!() }
    pub fn delete(&mut self, key: i64) { todo!() }
    pub fn flush(&mut self) { todo!() }
    pub fn get(&self, key: i64) -> Option<i64> { todo!() }
    pub fn compact_all(&mut self) { todo!() }
    pub fn scan(&self, lo: i64, hi: i64) -> Vec<(i64, i64)> { todo!() }
}
