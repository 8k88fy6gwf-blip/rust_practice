//! ALG-40: Robin Hood Hashing & SwissTable (hashbrown).
//!
//! Pure-`std` open-addressing Robin Hood hash map with probe-sequence-length
//! (PSL) stealing on insert and tombstone-free backward-shift deletion.

use std::borrow::Borrow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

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

fn hash_key<Q: Hash + ?Sized>(key: &Q) -> u64 {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    h.finish()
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

    fn grow(&mut self) {
        let new_cap = if self.slots.is_empty() {
            16
        } else {
            self.slots.len() * 2
        };
        let old = std::mem::replace(&mut self.slots, (0..new_cap).map(|_| None).collect());
        self.len = 0;
        for entry in old.into_iter().flatten() {
            self.insert_entry(Entry {
                dist: 0,
                ..entry
            });
        }
    }

    fn insert_entry(&mut self, mut entry: Entry<K, V>) -> Option<V> {
        let mask = self.slots.len() - 1;
        let mut idx = (entry.hash as usize) & mask;
        entry.dist = 0;

        loop {
            match self.slots[idx].as_mut() {
                None => {
                    self.slots[idx] = Some(entry);
                    self.len += 1;
                    return None;
                }
                Some(existing) if existing.hash == entry.hash && existing.key == entry.key => {
                    return Some(std::mem::replace(&mut existing.value, entry.value));
                }
                Some(existing) => {
                    if existing.dist < entry.dist {
                        std::mem::swap(existing, &mut entry);
                    }
                    entry.dist += 1;
                    idx = (idx + 1) & mask;
                }
            }
        }
    }

    /// Insert `(key, value)`, returning the previous value if `key` already existed.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.slots.is_empty() || (self.len + 1) * 4 >= self.slots.len() * 3 {
            self.grow();
        }
        let hash = hash_key(&key);
        self.insert_entry(Entry {
            key,
            value,
            hash,
            dist: 0,
        })
    }

    /// Look up a reference to the value associated with `key`.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.slots.is_empty() {
            return None;
        }
        let hash = hash_key(key);
        let mask = self.slots.len() - 1;
        let mut idx = (hash as usize) & mask;
        let mut dist = 0usize;

        loop {
            match self.slots[idx].as_ref() {
                None => return None,
                Some(e) if e.dist < dist => return None,
                Some(e) if e.hash == hash && e.key.borrow() == key => return Some(&e.value),
                Some(_) => {
                    dist += 1;
                    idx = (idx + 1) & mask;
                }
            }
        }
    }

    /// Remove `key` using tombstone-free backward-shift deletion.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.slots.is_empty() {
            return None;
        }
        let hash = hash_key(key);
        let mask = self.slots.len() - 1;
        let mut idx = (hash as usize) & mask;
        let mut dist = 0usize;

        let found = loop {
            match self.slots[idx].as_ref() {
                None => return None,
                Some(e) if e.dist < dist => return None,
                Some(e) if e.hash == hash && e.key.borrow() == key => break idx,
                Some(_) => {
                    dist += 1;
                    idx = (idx + 1) & mask;
                }
            }
        };

        let removed = self.slots[found].take().map(|e| e.value);
        self.len -= 1;

        // Backward-shift subsequent entries that have probe distance > 0.
        let mut cur = found;
        loop {
            let next = (cur + 1) & mask;
            match self.slots[next].as_ref() {
                Some(e) if e.dist > 0 => {
                    let mut moved = self.slots[next].take().unwrap();
                    moved.dist -= 1;
                    self.slots[cur] = Some(moved);
                    cur = next;
                }
                _ => break,
            }
        }

        removed
    }
}
