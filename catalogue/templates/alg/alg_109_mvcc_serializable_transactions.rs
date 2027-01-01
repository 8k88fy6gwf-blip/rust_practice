//! Starter for serializable MVCC transactions.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct Transaction { pub id: u64, pub snapshot: u64, pub writes: BTreeMap<String, i64>, pub reads: BTreeSet<String> }
#[derive(Debug, Clone, Default)]
pub struct SerializableMvcc { versions: std::collections::HashMap<String, Vec<(u64, i64)>>, commit_seq: u64, next_tx: u64, active: std::collections::HashMap<u64, Transaction> }
impl SerializableMvcc {
    pub fn new() -> Self { todo!() }
    pub fn begin(&mut self) -> u64 { todo!() }
    pub fn begin_snapshot(&self) -> u64 { todo!() }
    pub fn read(&mut self, tx: u64, key: &str) -> Option<i64> { todo!() }
    pub fn write(&mut self, tx: u64, key: &str, value: i64) -> bool { todo!() }
    pub fn latest(&self, key: &str) -> Option<i64> { todo!() }
    pub fn active_count(&self) -> usize { todo!() }
    pub fn commit(&mut self, tx: u64) -> Result<u64, ()> { todo!() }
    pub fn abort(&mut self, tx: u64) -> bool { todo!() }
    pub fn latest_ts(&self, key: &str) -> Option<u64> { todo!() }
}
