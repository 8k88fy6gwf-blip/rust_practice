//! Project 05 — Mini-Redis (Key-Value Store with TTL) — Reference Solution

use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Entry {
    value: String,
    expires_at_ms: Option<u64>,
}

impl Entry {
    fn is_expired(&self, now_ms: u64) -> bool {
        matches!(self.expires_at_ms, Some(deadline) if now_ms >= deadline)
    }
}

/// Thread-shareable (when wrapped in `Arc<RwLock<KvStore>>`) TTL key-value store.
#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, Entry>,
}

impl KvStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// Sets `key` to `value`, optionally expiring at `now_ms + ttl_ms`.
    pub fn set(&mut self, key: String, value: String, ttl_ms: Option<u64>, now_ms: u64) {
        let expires_at_ms = ttl_ms.map(|ttl| now_ms.saturating_add(ttl));
        self.map.insert(key, Entry { value, expires_at_ms });
    }

    /// Gets the live value for `key` at `now_ms`, lazily removing expired entries.
    pub fn get(&mut self, key: &str, now_ms: u64) -> Option<String> {
        let expired = self.map.get(key).is_some_and(|e| e.is_expired(now_ms));
        if expired {
            self.map.remove(key);
            return None;
        }
        self.map.get(key).map(|e| e.value.clone())
    }

    /// Deletes `key`, returning `true` if a live entry was removed.
    pub fn del(&mut self, key: &str, now_ms: u64) -> bool {
        self.map
            .remove(key)
            .is_some_and(|e| !e.is_expired(now_ms))
    }

    /// Purges expired entries and returns the count of remaining live keys.
    pub fn len_live(&mut self, now_ms: u64) -> usize {
        self.map.retain(|_, e| !e.is_expired(now_ms));
        self.map.len()
    }

    /// Executes a whitespace-delimited command (`PING`, `GET`, `SET k v [EX s]`, `DEL k`).
    pub fn execute(&mut self, line: &str, now_ms: u64) -> String {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return "ERR empty command".to_string();
        }
        match parts[0].to_ascii_uppercase().as_str() {
            "PING" => "PONG".to_string(),
            "GET" if parts.len() == 2 => match self.get(parts[1], now_ms) {
                Some(v) => v,
                None => "(nil)".to_string(),
            },
            "SET" if parts.len() == 3 => {
                self.set(parts[1].to_string(), parts[2].to_string(), None, now_ms);
                "OK".to_string()
            }
            "SET" if parts.len() == 5 && parts[3].eq_ignore_ascii_case("EX") => {
                match parts[4].parse::<u64>() {
                    Ok(secs) => {
                        let ttl_ms = secs.saturating_mul(1000);
                        self.set(parts[1].to_string(), parts[2].to_string(), Some(ttl_ms), now_ms);
                        "OK".to_string()
                    }
                    Err(_) => "ERR invalid expire time".to_string(),
                }
            }
            "DEL" if parts.len() == 2 => {
                if self.del(parts[1], now_ms) {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            _ => "ERR unknown or malformed command".to_string(),
        }
    }
}
