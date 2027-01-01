//! LRU, LRU-K, CLOCK (second chance), and ARC adaptive replacement caches.

use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone)]
struct LruEntry { value: u64, history: VecDeque<u64> }

#[derive(Debug, Clone)]
pub struct LruKCache {
    capacity: usize,
    k: usize,
    clock: u64,
    entries: HashMap<u64, LruEntry>,
    pub evictions: usize,
}

impl LruKCache {
    pub fn new(capacity: usize, k: usize) -> Self {
        assert!(k >= 1);
        Self { capacity, k, clock: 0, entries: HashMap::new(), evictions: 0 }
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    fn touch(&mut self, e: &mut LruEntry) {
        e.history.push_front(self.clock);
        e.history.truncate(self.k);
    }
    pub fn get(&mut self, key: u64) -> Option<u64> {
        self.clock += 1;
        let now = self.clock;
        if let Some(e) = self.entries.get_mut(&key) {
            e.history.push_front(now);
            e.history.truncate(self.k);
            Some(e.value)
        } else { None }
    }
    fn evict_one(&mut self) {
        let victim = self.entries.iter().min_by_key(|(&key, e)| {
            let kth = if e.history.len() == self.k { *e.history.back().unwrap() } else { 0 };
            (kth, *e.history.front().unwrap_or(&0), key)
        }).map(|(&k, _)| k);
        if let Some(k) = victim {
            self.entries.remove(&k);
            self.evictions += 1;
        }
    }
    pub fn put(&mut self, key: u64, value: u64) {
        if self.capacity == 0 { return; }
        self.clock += 1;
        let now = self.clock;
        if let Some(e) = self.entries.get_mut(&key) {
            e.value = value;
            e.history.push_front(now);
            e.history.truncate(self.k);
            return;
        }
        if self.entries.len() >= self.capacity { self.evict_one(); }
        let mut history = VecDeque::new();
        history.push_front(now);
        self.entries.insert(key, LruEntry { value, history });
    }
    pub fn contains(&self, key: u64) -> bool { self.entries.contains_key(&key) }
    pub fn kth_access(&self, key: u64) -> Option<u64> {
        let e = self.entries.get(&key)?;
        if e.history.len() == self.k { e.history.back().copied() } else { None }
    }
}

#[derive(Debug, Clone)]
struct ClockSlot { key: Option<u64>, value: u64, referenced: bool }

#[derive(Debug, Clone)]
pub struct ClockCache {
    capacity: usize,
    slots: Vec<ClockSlot>,
    index: HashMap<u64, usize>,
    hand: usize,
    pub evictions: usize,
}

impl ClockCache {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, slots: Vec::new(), index: HashMap::new(), hand: 0, evictions: 0 }
    }
    pub fn len(&self) -> usize { self.index.len() }
    pub fn get(&mut self, key: u64) -> Option<u64> {
        let &i = self.index.get(&key)?;
        self.slots[i].referenced = true;
        Some(self.slots[i].value)
    }
    pub fn put(&mut self, key: u64, value: u64) {
        if self.capacity == 0 { return; }
        if let Some(&i) = self.index.get(&key) {
            self.slots[i].value = value;
            self.slots[i].referenced = true;
            return;
        }
        if self.slots.len() < self.capacity {
            let i = self.slots.len();
            self.slots.push(ClockSlot { key: Some(key), value, referenced: true });
            self.index.insert(key, i);
            return;
        }
        loop {
            let i = self.hand;
            self.hand = (self.hand + 1) % self.capacity;
            if self.slots[i].referenced {
                self.slots[i].referenced = false;
            } else {
                if let Some(old) = self.slots[i].key { self.index.remove(&old); }
                self.slots[i] = ClockSlot { key: Some(key), value, referenced: true };
                self.index.insert(key, i);
                self.evictions += 1;
                break;
            }
        }
    }
    pub fn contains(&self, key: u64) -> bool { self.index.contains_key(&key) }
}

#[derive(Debug, Clone)]
pub struct ArcCache {
    capacity: usize,
    t1: VecDeque<u64>,
    t2: VecDeque<u64>,
    b1: VecDeque<u64>,
    b2: VecDeque<u64>,
    cache: HashMap<u64, u64>,
    pub p: usize,
    pub hits: usize,
    pub misses: usize,
}

fn move_to_front(q: &mut VecDeque<u64>, key: u64) {
    if let Some(pos) = q.iter().position(|&x| x == key) { q.remove(pos); }
    q.push_front(key);
}
fn remove_key(q: &mut VecDeque<u64>, key: u64) -> bool {
    if let Some(pos) = q.iter().position(|&x| x == key) { q.remove(pos); true } else { false }
}

impl ArcCache {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, t1: VecDeque::new(), t2: VecDeque::new(), b1: VecDeque::new(), b2: VecDeque::new(),
               cache: HashMap::new(), p: 0, hits: 0, misses: 0 }
    }
    pub fn len(&self) -> usize { self.cache.len() }
    pub fn get(&mut self, key: u64) -> Option<u64> {
        if let Some(&v) = self.cache.get(&key) {
            self.hits += 1;
            if self.t1.iter().any(|&x| x == key) { remove_key(&mut self.t1, key); move_to_front(&mut self.t2, key); }
            else { remove_key(&mut self.t2, key); move_to_front(&mut self.t2, key); }
            return Some(v);
        }
        self.misses += 1;
        None
    }
    fn replace(&mut self, incoming: u64) {
        if !self.t1.is_empty() && (self.t1.len() > self.p || (self.b2.contains(&incoming) && self.t1.len() == self.p)) {
            if let Some(old) = self.t1.pop_back() {
                self.cache.remove(&old);
                self.b1.push_front(old);
            }
        } else if let Some(old) = self.t2.pop_back() {
            self.cache.remove(&old);
            self.b2.push_front(old);
        }
    }
    pub fn put(&mut self, key: u64, value: u64) {
        if self.capacity == 0 { return; }
        if self.cache.contains_key(&key) {
            self.cache.insert(key, value);
            if self.t1.contains(&key) { remove_key(&mut self.t1, key); move_to_front(&mut self.t2, key); }
            else { move_to_front(&mut self.t2, key); }
            return;
        }
        if self.cache.len() < self.capacity {
            remove_key(&mut self.b1, key);
            remove_key(&mut self.b2, key);
            self.cache.insert(key, value);
            self.t1.push_front(key);
            return;
        }
        if self.b1.contains(&key) {
            let delta = ((self.b2.len() as f64) / (self.b1.len().max(1) as f64)).max(1.0) as usize;
            self.p = (self.p + delta).min(self.capacity);
            remove_key(&mut self.b1, key);
            self.replace(key);
            self.cache.insert(key, value);
            self.t2.push_front(key);
            return;
        }
        if self.b2.contains(&key) {
            let delta = ((self.b1.len() as f64) / (self.b2.len().max(1) as f64)).max(1.0) as usize;
            self.p = self.p.saturating_sub(delta);
            remove_key(&mut self.b2, key);
            self.replace(key);
            self.cache.insert(key, value);
            self.t2.push_front(key);
            return;
        }
        if self.t1.len() + self.b1.len() == self.capacity {
            if self.t1.len() < self.capacity {
                self.b1.pop_back();
                self.replace(key);
            } else if let Some(old) = self.t1.pop_back() {
                self.cache.remove(&old);
            }
        } else {
            let total = self.t1.len() + self.t2.len() + self.b1.len() + self.b2.len();
            if total >= self.capacity {
                if total == 2 * self.capacity { self.b2.pop_back(); }
                self.replace(key);
            }
        }
        self.cache.insert(key, value);
        self.t1.push_front(key);
    }
    pub fn ghost_sizes(&self) -> (usize, usize) { (self.b1.len(), self.b2.len()) }
    pub fn contains(&self, key: u64) -> bool { self.cache.contains_key(&key) }
}
