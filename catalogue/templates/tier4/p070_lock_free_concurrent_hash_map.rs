//! Project 70: Lock-Free Concurrent Hash Map
//!
//! Pure-safe-Rust fixed-capacity open-addressing hash table using atomic CAS
//! loops on keys/values (reserved sentinels: `0` = empty, `u64::MAX` = tombstone).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CasError {
    ReservedKey,
    TableFull,
}

/// Lock-free open-addressing `u64 -> u64` hash table backed by atomics.
pub struct CasTable {
    // Internal boxed slice of atomic slots.
}

impl CasTable {
    /// Creates a table with `capacity` rounded up to a power of two (minimum 4).
    pub fn new(capacity: usize) -> Self {
        let _ = capacity;
        todo!("allocate atomic slot array")
    }

    pub fn capacity(&self) -> usize {
        todo!("return slot count")
    }

    /// Inserts or updates `key -> value` using atomic compare-and-exchange.
    pub fn insert(&self, key: u64, value: u64) -> Result<(), CasError> {
        let _ = (key, value);
        todo!("probe linearly and CAS key/value")
    }

    /// Looks up the current value for `key` without taking any locks.
    pub fn get(&self, key: u64) -> Option<u64> {
        let _ = key;
        todo!("probe linearly for key and check active flag")
    }

    /// Removes `key` by marking its slot deleted. Returns previous value if present.
    pub fn remove(&self, key: u64) -> Option<u64> {
        let _ = key;
        todo!("mark key slot tombstoned and return previous value")
    }

    /// Approximate count of live entries.
    pub fn len(&self) -> usize {
        todo!("count active entries")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
