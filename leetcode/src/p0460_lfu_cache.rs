//! LeetCode 460. LFU Cache (Hard)
//!
//! Each frequency owns a bucket containing a doubly linked list of cache
//! entries, ordered from least to most recently used.  Buckets themselves
//! are indexed by frequency and `min_freq` tracks the lowest non-empty one,
//! yielding O(1) expected time for both `get` and `put`.
//!
//! Time: O(1) expected per operation.  Space: O(capacity).

use std::collections::HashMap;

#[derive(Default)]
struct Bucket {
    head: Option<usize>,
    tail: Option<usize>,
}

struct Node {
    key: i32,
    value: i32,
    freq: u32,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LFUCache {
    capacity: usize,
    map: HashMap<i32, usize>,
    nodes: Vec<Option<Node>>,
    buckets: HashMap<u32, Bucket>,
    free: Vec<usize>,
    min_freq: u32,
}

impl LFUCache {
    pub fn new(capacity: i32) -> Self {
        Self {
            capacity: capacity.max(0) as usize,
            map: HashMap::new(),
            nodes: Vec::new(),
            buckets: HashMap::new(),
            free: Vec::new(),
            min_freq: 0,
        }
    }

    fn allocate(&mut self, key: i32, value: i32) -> usize {
        let node = Node {
            key,
            value,
            freq: 1,
            prev: None,
            next: None,
        };
        if let Some(idx) = self.free.pop() {
            self.nodes[idx] = Some(node);
            idx
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }

    fn push_back(&mut self, freq: u32, idx: usize) {
        let prev = self.buckets.get(&freq).and_then(|bucket| bucket.tail);
        {
            let node = self.nodes[idx].as_mut().unwrap();
            node.freq = freq;
            node.prev = prev;
            node.next = None;
        }
        if let Some(prev) = prev {
            self.nodes[prev].as_mut().unwrap().next = Some(idx);
        }
        let bucket = self.buckets.entry(freq).or_default();
        if prev.is_none() {
            bucket.head = Some(idx);
        }
        bucket.tail = Some(idx);
    }

    fn unlink(&mut self, idx: usize) -> u32 {
        let (freq, prev, next) = {
            let node = self.nodes[idx].as_ref().unwrap();
            (node.freq, node.prev, node.next)
        };

        if let Some(prev) = prev {
            self.nodes[prev].as_mut().unwrap().next = next;
        }
        if let Some(next) = next {
            self.nodes[next].as_mut().unwrap().prev = prev;
        }

        let emptied = {
            let bucket = self.buckets.get_mut(&freq).unwrap();
            if prev.is_none() {
                bucket.head = next;
            }
            if next.is_none() {
                bucket.tail = prev;
            }
            bucket.head.is_none()
        };
        if emptied {
            self.buckets.remove(&freq);
        }

        {
            let node = self.nodes[idx].as_mut().unwrap();
            node.prev = None;
            node.next = None;
        }

        freq
    }

    fn touch(&mut self, idx: usize) {
        let old_freq = self.unlink(idx);
        let new_freq = old_freq + 1;
        if old_freq == self.min_freq && !self.buckets.contains_key(&old_freq) {
            self.min_freq = new_freq;
        }
        self.push_back(new_freq, idx);
    }

    pub fn get(&mut self, key: i32) -> i32 {
        if let Some(&idx) = self.map.get(&key) {
            let value = self.nodes[idx].as_ref().unwrap().value;
            self.touch(idx);
            value
        } else {
            -1
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.capacity == 0 {
            return;
        }

        if let Some(&idx) = self.map.get(&key) {
            self.nodes[idx].as_mut().unwrap().value = value;
            self.touch(idx);
            return;
        }

        if self.map.len() == self.capacity {
            let evict_idx = match self
                .buckets
                .get(&self.min_freq)
                .and_then(|bucket| bucket.head)
            {
                Some(idx) => idx,
                None => return,
            };
            let evicted_key = self.nodes[evict_idx].as_ref().unwrap().key;
            self.unlink(evict_idx);
            self.map.remove(&evicted_key);
            self.nodes[evict_idx] = None;
            self.free.push(evict_idx);
        }

        let idx = self.allocate(key, value);
        self.map.insert(key, idx);
        self.push_back(1, idx);
        self.min_freq = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_example() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        cache.put(3, 3);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);
        cache.put(4, 4);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }

    #[test]
    fn tie_breaking_uses_lru() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        assert_eq!(cache.get(2), 2);
        // Both keys now have frequency 2; key 1 was used least recently.
        cache.put(3, 3);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
    }

    #[test]
    fn updating_existing_key_increments_frequency() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(1, 10);
        cache.put(2, 2);
        // key 1 has frequency 2, key 2 has frequency 1 -> evict key 2.
        cache.put(3, 3);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);
    }

    #[test]
    fn capacity_one_and_zero() {
        let mut cache = LFUCache::new(1);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 2);
        cache.put(3, 3);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);

        let mut empty = LFUCache::new(0);
        empty.put(1, 1);
        assert_eq!(empty.get(1), -1);
    }

    #[test]
    fn lru_within_same_frequency() {
        let mut cache = LFUCache::new(3);
        cache.put(1, 1);
        cache.put(2, 2);
        cache.put(3, 3);
        assert_eq!(cache.get(1), 1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
        // All keys now have frequency 2; key 1 is the least recently used.
        cache.put(4, 4);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 2);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }
}
