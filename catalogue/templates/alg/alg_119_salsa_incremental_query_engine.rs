//! Starter for an incremental memoized query engine.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default)]
pub struct IncrementalEngine { pub revision: u64, pub recomputations: u64 }
impl IncrementalEngine {
    pub fn new() -> Self { todo!() }
    pub fn input(&self, key: &str) -> i64 { todo!() }
    pub fn set_input(&mut self, key: &str, value: i64) -> bool { todo!() }
    pub fn memoize<F: FnOnce(&Self) -> i64>(&mut self, key: &str, deps: &[&str], compute: F) -> i64 { todo!() }
    pub fn cached(&self, key: &str) -> Option<i64> { todo!() }
    pub fn version_of(&self, key: &str) -> Option<u64> { todo!() }
    pub fn is_dirty(&self, key: &str) -> bool { todo!() }
    pub fn clear(&mut self) { todo!() }
}
