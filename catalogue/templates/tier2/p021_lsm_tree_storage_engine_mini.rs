//! Project 21: LSM-Tree Storage Engine (Mini-RocksDB)
//!
//! Implement a pure-`std` WAL binary record codec with CRC32 checksums,
//! an in-memory sorted MemTable supporting puts and tombstones, and a
//! multi-way merge for flushing/compacting SSTable runs (newest wins).

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalError {
    Truncated,
    InvalidTag(u8),
    ChecksumMismatch { expected: u32, actual: u32 },
}

/// Compute the IEEE 802.3 CRC32 checksum of `bytes`.
pub fn crc32(bytes: &[u8]) -> u32 {
    todo!()
}

/// Encode a single WAL record as `[tag:1][klen:4][vlen:4][key][val][crc32:4]` (little-endian).
pub fn encode_record(record: &Record) -> Vec<u8> {
    todo!()
}

/// Decode a sequence of WAL records from a byte slice, verifying checksums.
pub fn decode_records(bytes: &[u8]) -> Result<Vec<Record>, WalError> {
    todo!()
}

/// Sorted in-memory table backing writes before SSTable flush.
#[derive(Debug, Default)]
pub struct MemTable {
    entries: BTreeMap<Vec<u8>, Option<Vec<u8>>>,
}

impl MemTable {
    pub fn new() -> Self {
        todo!()
    }

    pub fn put(&mut self, key: Vec<u8>, value: Vec<u8>) {
        todo!()
    }

    pub fn delete(&mut self, key: Vec<u8>) {
        todo!()
    }

    /// Returns `Some(Some(val))` if present, `Some(None)` if tombstoned, or `None` if absent.
    pub fn get(&self, key: &[u8]) -> Option<Option<&[u8]>> {
        todo!()
    }

    pub fn apply_record(&mut self, record: Record) {
        todo!()
    }

    /// Replay a serialized WAL buffer into this MemTable.
    pub fn replay_wal(&mut self, wal_bytes: &[u8]) -> Result<usize, WalError> {
        todo!()
    }

    /// Drain all entries (including tombstones) in sorted key order.
    pub fn flush_entries(&mut self) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

/// Merge sorted SSTable runs ordered from oldest (index 0) to newest (last).
/// Newer entries override older ones; tombstones are dropped in the final output.
pub fn merge_sstables(runs: &[Vec<(Vec<u8>, Option<Vec<u8>>)>]) -> Vec<(Vec<u8>, Vec<u8>)> {
    todo!()
}
