//! Versioned key-value store with snapshot reads.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version { pub ts: u64, pub value: i64 }

#[derive(Debug, Clone, Default)]
pub struct MvccStore {
    versions: HashMap<String, Vec<Version>>,
    clock: u64,
}

impl MvccStore {
    pub fn new() -> Self { Self::default() }
    pub fn begin_snapshot(&self) -> u64 { self.clock }
    pub fn commit_put(&mut self, key: &str, value: i64) -> u64 {
        self.clock += 1;
        let entry = self.versions.entry(key.to_string()).or_default();
        entry.push(Version { ts: self.clock, value });
        self.clock
    }
    pub fn read_at(&self, key: &str, snapshot: u64) -> Option<i64> {
        let entry = self.versions.get(key)?;
        entry.iter().rev().find(|v| v.ts <= snapshot).map(|v| v.value)
    }
    pub fn latest(&self, key: &str) -> Option<i64> {
        let snap = self.begin_snapshot();
        self.read_at(key, snap)
    }
    pub fn version_count(&self, key: &str) -> usize {
        self.versions.get(key).map_or(0, |v| v.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_isolation_repeats_old_reads() {
        let mut store = MvccStore::new();
        let t1 = store.commit_put("balance", 100);
        let snap_a = store.begin_snapshot();
        let t2 = store.commit_put("balance", 50);
        assert!(t2 > t1);
        assert_eq!(store.read_at("balance", snap_a), Some(100));
        assert_eq!(store.read_at("balance", store.begin_snapshot()), Some(50));
        assert_eq!(store.latest("balance"), Some(50));
        assert_eq!(store.version_count("balance"), 2);
    }

    #[test]
    fn missing_keys_and_old_snapshots() {
        let mut store = MvccStore::new();
        let before = store.begin_snapshot();
        store.commit_put("x", 7);
        assert_eq!(store.read_at("x", before), None);
        assert_eq!(store.read_at("missing", 100), None);
        assert_eq!(store.latest("x"), Some(7));
    }
}
