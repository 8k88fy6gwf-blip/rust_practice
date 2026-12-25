//! Project 84: Distributed Transactional SQL Database
//!
//! Pure-`std` Multi-Version Concurrency Control (MVCC) store with snapshot reads
//! and first-committer-wins write-write conflict detection.

/// Opaque transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TxId(pub u64);

/// Errors returned when committing a transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxError {
    UnknownTx(TxId),
    WriteConflict { key: String },
}

/// In-memory MVCC key-value store supporting snapshot isolation.
#[derive(Debug, Default)]
pub struct MvccStore {
    // Versioned history per key, commit timestamp counter, and active tx buffers.
}

impl MvccStore {
    pub fn new() -> Self {
        todo!("initialize empty MVCC store")
    }

    /// Starts a new transaction observing the latest committed snapshot.
    pub fn begin(&mut self) -> TxId {
        todo!("assign TxId and capture snapshot timestamp")
    }

    /// Reads `key` as seen by transaction `tx` (read-your-own-writes + snapshot).
    pub fn get(&self, tx: TxId, key: &str) -> Result<Option<String>, TxError> {
        let _ = (tx, key);
        todo!("check write buffer then latest committed version <= snapshot_ts")
    }

    /// Buffers a write of `key -> value` inside `tx`.
    pub fn put(&mut self, tx: TxId, key: impl Into<String>, value: impl Into<String>) -> Result<(), TxError> {
        let _ = (tx, key, value);
        todo!("record pending write")
    }

    /// Buffers a tombstone deletion of `key` inside `tx`.
    pub fn delete(&mut self, tx: TxId, key: impl Into<String>) -> Result<(), TxError> {
        let _ = (tx, key);
        todo!("record pending delete")
    }

    /// Aborts `tx`, discarding all buffered writes.
    pub fn abort(&mut self, tx: TxId) {
        let _ = tx;
        todo!("remove active tx")
    }

    /// Atomically commits `tx`, returning `WriteConflict` if any written key
    /// was committed by another transaction after `tx`'s snapshot timestamp.
    pub fn commit(&mut self, tx: TxId) -> Result<u64, TxError> {
        let _ = tx;
        todo!("check write-write conflicts, assign commit_ts, apply versions")
    }
}
