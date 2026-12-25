//! Project 05 — Mini-Redis (Key-Value Store with TTL)
//!
//! Core in-memory key-value store supporting `GET`, `SET [EX secs]`, `DEL`, and
//! `PING` with deterministic millisecond timestamps for TTL expiration.

use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Entry {
    value: String,
    expires_at_ms: Option<u64>,
}

/// Thread-shareable (when wrapped in `Arc<RwLock<KvStore>>`) TTL key-value store.
#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, Entry>,
}

impl KvStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        todo!("initialize empty HashMap")
    }

    /// Sets `key` to `value`, optionally expiring at `now_ms + ttl_ms`.
    pub fn set(&mut self, key: String, value: String, ttl_ms: Option<u64>, now_ms: u64) {
        todo!("insert Entry with optional expires_at_ms")
    }

    /// Gets the live value for `key` at `now_ms`, lazily removing expired entries.
    pub fn get(&mut self, key: &str, now_ms: u64) -> Option<String> {
        todo!("return value if present and not expired; remove if expired")
    }

    /// Deletes `key`, returning `true` if a live entry was removed.
    pub fn del(&mut self, key: &str, now_ms: u64) -> bool {
        todo!("remove key and return whether it existed and was unexpired")
    }

    /// Purges expired entries and returns the count of remaining live keys.
    pub fn len_live(&mut self, now_ms: u64) -> usize {
        todo!("retain only unexpired entries and return map.len()")
    }

    /// Executes a whitespace-delimited command (`PING`, `GET`, `SET k v [EX s]`, `DEL k`).
    pub fn execute(&mut self, line: &str, now_ms: u64) -> String {
        todo!("parse command line and dispatch to store methods")
    }
}
