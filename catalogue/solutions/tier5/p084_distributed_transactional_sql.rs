//! Project 84: Distributed Transactional SQL Database
//!
//! Pure-`std` Multi-Version Concurrency Control (MVCC) store with snapshot reads
//! and first-committer-wins write-write conflict detection.

use std::collections::HashMap;

/// Opaque transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TxId(pub u64);

/// Errors returned when committing a transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxError {
    UnknownTx(TxId),
    WriteConflict { key: String },
}

#[derive(Debug)]
struct ActiveTx {
    snapshot_ts: u64,
    writes: HashMap<String, Option<String>>,
}

/// In-memory MVCC key-value store supporting snapshot isolation.
#[derive(Debug, Default)]
pub struct MvccStore {
    next_tx_id: u64,
    commit_ts: u64,
    versions: HashMap<String, Vec<(u64, Option<String>)>>,
    active: HashMap<TxId, ActiveTx>,
}

impl MvccStore {
    pub fn new() -> Self {
        Self {
            next_tx_id: 1,
            commit_ts: 0,
            versions: HashMap::new(),
            active: HashMap::new(),
        }
    }

    /// Starts a new transaction observing the latest committed snapshot.
    pub fn begin(&mut self) -> TxId {
        let id = TxId(self.next_tx_id);
        self.next_tx_id += 1;
        self.active.insert(
            id,
            ActiveTx {
                snapshot_ts: self.commit_ts,
                writes: HashMap::new(),
            },
        );
        id
    }

    /// Reads `key` as seen by transaction `tx` (read-your-own-writes + snapshot).
    pub fn get(&self, tx: TxId, key: &str) -> Result<Option<String>, TxError> {
        let state = self.active.get(&tx).ok_or(TxError::UnknownTx(tx))?;
        if let Some(pending) = state.writes.get(key) {
            return Ok(pending.clone());
        }
        let val = self.versions.get(key).and_then(|hist| {
            hist.iter()
                .rev()
                .find(|(ts, _)| *ts <= state.snapshot_ts)
                .and_then(|(_, v)| v.clone())
        });
        Ok(val)
    }

    /// Buffers a write of `key -> value` inside `tx`.
    pub fn put(
        &mut self,
        tx: TxId,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<(), TxError> {
        let state = self.active.get_mut(&tx).ok_or(TxError::UnknownTx(tx))?;
        state.writes.insert(key.into(), Some(value.into()));
        Ok(())
    }

    /// Buffers a tombstone deletion of `key` inside `tx`.
    pub fn delete(&mut self, tx: TxId, key: impl Into<String>) -> Result<(), TxError> {
        let state = self.active.get_mut(&tx).ok_or(TxError::UnknownTx(tx))?;
        state.writes.insert(key.into(), None);
        Ok(())
    }

    /// Aborts `tx`, discarding all buffered writes.
    pub fn abort(&mut self, tx: TxId) {
        self.active.remove(&tx);
    }

    /// Atomically commits `tx`, returning `WriteConflict` if any written key
    /// was committed by another transaction after `tx`'s snapshot timestamp.
    pub fn commit(&mut self, tx: TxId) -> Result<u64, TxError> {
        let state = self.active.remove(&tx).ok_or(TxError::UnknownTx(tx))?;
        if state.writes.is_empty() {
            return Ok(state.snapshot_ts);
        }

        for key in state.writes.keys() {
            if let Some(latest_ts) = self.versions.get(key).and_then(|h| h.last().map(|(ts, _)| *ts))
            {
                if latest_ts > state.snapshot_ts {
                    return Err(TxError::WriteConflict { key: key.clone() });
                }
            }
        }

        self.commit_ts += 1;
        let ts = self.commit_ts;
        for (key, val) in state.writes {
            self.versions.entry(key).or_default().push((ts, val));
        }
        Ok(ts)
    }
}
