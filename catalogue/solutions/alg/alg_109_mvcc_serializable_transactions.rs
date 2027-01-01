//! Snapshot-isolated MVCC key-value store with optimistic serializability checks.

use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub struct Transaction {
    pub id: u64,
    pub snapshot: u64,
    pub writes: BTreeMap<String, i64>,
    pub reads: BTreeSet<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SerializableMvcc {
    versions: HashMap<String, Vec<(u64, i64)>>,
    commit_seq: u64,
    next_tx: u64,
    active: HashMap<u64, Transaction>,
}

impl SerializableMvcc {
    pub fn new() -> Self { Self::default() }
    pub fn begin(&mut self) -> u64 {
        let id = self.next_tx;
        self.next_tx += 1;
        self.active.insert(id, Transaction { id, snapshot: self.commit_seq, writes: BTreeMap::new(), reads: BTreeSet::new() });
        id
    }
    pub fn begin_snapshot(&self) -> u64 { self.commit_seq }
    fn latest_at(&self, key: &str, snapshot: u64) -> Option<i64> {
        self.versions.get(key)?.iter().rev().find(|&&(ts, _)| ts <= snapshot).map(|&(_, v)| v)
    }
    pub fn read(&mut self, tx: u64, key: &str) -> Option<i64> {
        let (snapshot, own) = {
            let t = self.active.get_mut(&tx)?;
            t.reads.insert(key.to_string());
            (t.snapshot, t.writes.get(key).copied())
        };
        own.or_else(|| self.latest_at(key, snapshot))
    }
    pub fn write(&mut self, tx: u64, key: &str, value: i64) -> bool {
        if let Some(t) = self.active.get_mut(&tx) {
            t.writes.insert(key.to_string(), value);
            true
        } else { false }
    }
    pub fn latest(&self, key: &str) -> Option<i64> { self.latest_at(key, self.commit_seq) }
    pub fn active_count(&self) -> usize { self.active.len() }

    pub fn commit(&mut self, tx: u64) -> Result<u64, ()> {
        let txn = self.active.remove(&tx).ok_or(())?;
        for key in &txn.reads {
            if let Some(versions) = self.versions.get(key) {
                if versions.iter().any(|&(ts, _)| ts > txn.snapshot) { return Err(()); }
            }
        }
        for key in txn.writes.keys() {
            if let Some(versions) = self.versions.get(key) {
                if versions.iter().any(|&(ts, _)| ts > txn.snapshot) { return Err(()); }
            }
        }
        self.commit_seq += 1;
        for (key, value) in txn.writes {
            self.versions.entry(key).or_default().push((self.commit_seq, value));
        }
        Ok(self.commit_seq)
    }
    pub fn abort(&mut self, tx: u64) -> bool { self.active.remove(&tx).is_some() }
    pub fn latest_ts(&self, key: &str) -> Option<u64> {
        self.versions.get(key).and_then(|v| v.last().map(|&(ts, _)| ts))
    }
}
