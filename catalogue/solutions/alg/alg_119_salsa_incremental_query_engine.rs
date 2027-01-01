//! Incremental memoized query engine with revisioned inputs and dirty propagation.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
struct Memo { value: i64, version: u64, deps: Vec<String> }

#[derive(Debug, Clone, Default)]
pub struct IncrementalEngine {
    pub revision: u64,
    inputs: BTreeMap<String, i64>,
    pub recomputations: u64,
    memos: BTreeMap<String, Memo>,
    dirty: BTreeSet<String>,
    version_counter: u64,
}

impl IncrementalEngine {
    pub fn new() -> Self { Self::default() }
    pub fn input(&self, key: &str) -> i64 { self.inputs.get(key).copied().unwrap_or(0) }
    pub fn set_input(&mut self, key: &str, value: i64) -> bool {
        if self.inputs.get(key).copied() == Some(value) { return false; }
        self.inputs.insert(key.to_string(), value);
        self.revision += 1;
        let mut queue = vec![key.to_string()];
        let mut seen = BTreeSet::new();
        while let Some(dep) = queue.pop() {
            if !seen.insert(dep.clone()) { continue; }
            for (memo_key, memo) in &self.memos {
                if memo.deps.iter().any(|d| d == &dep) && self.dirty.insert(memo_key.clone()) {
                    queue.push(memo_key.clone());
                }
            }
        }
        true
    }
    pub fn memoize<F: FnOnce(&Self) -> i64>(&mut self, key: &str, deps: &[&str], compute: F) -> i64 {
        if let Some(memo) = self.memos.get(key) {
            if !self.dirty.contains(key) { return memo.value; }
        }
        let value = compute(self);
        let old = self.memos.get(key).cloned();
        let version = match &old {
            Some(m) if m.value == value => m.version,
            _ => { self.version_counter += 1; self.version_counter }
        };
        self.recomputations += 1;
        self.dirty.remove(key);
        self.memos.insert(key.to_string(), Memo { value, version, deps: deps.iter().map(|s| s.to_string()).collect() });
        value
    }
    pub fn cached(&self, key: &str) -> Option<i64> { self.memos.get(key).map(|m| m.value) }
    pub fn version_of(&self, key: &str) -> Option<u64> { self.memos.get(key).map(|m| m.version) }
    pub fn is_dirty(&self, key: &str) -> bool { self.dirty.contains(key) }
    pub fn clear(&mut self) { self.memos.clear(); self.dirty.clear(); }
}
