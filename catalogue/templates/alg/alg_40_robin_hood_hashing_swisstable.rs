//! ALG-40: Robin Hood Hashing & SwissTable (hashbrown).
//!
//! Pure-`std` open-addressing Robin Hood hash map with probe-sequence-length
//! (PSL) stealing on insert and tombstone-free backward-shift deletion.

use std::borrow::Borrow;
use std::hash::Hash;

/// Open-addressing hash map using Robin Hood probing and backward-shift delete.
#[derive(Debug, Clone)]
pub struct RobinHoodMap<K, V> {
    slots: Vec<Option<Entry<K, V>>>,
    len: usize,
}

#[derive(Debug, Clone)]
struct Entry<K, V> {
    key: K,
    value: V,
    hash: u64,
    dist: usize,
}

impl<K: Eq + Hash, V> Default for RobinHoodMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash, V> RobinHoodMap<K, V> {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Insert `(key, value)`, returning the previous value if `key` already existed.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let _ = (key, value);
        todo!()
    }

    /// Look up a reference to the value associated with `key`.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let _ = key;
        todo!()
    }

    /// Remove `key` using tombstone-free backward-shift deletion.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let _ = key;
        todo!()
    }
}
