//! LeetCode 432. All O`one Data Structure (Hard)
//!
//! Keys with the same count live in a bucket, and buckets are kept in a
//! doubly linked list sorted by count.  Incrementing or decrementing a key
//! moves it to the adjacent bucket (creating one if necessary); the minimum
//! and maximum keys are found at the head and tail buckets.
//!
//! Time: O(1) expected per operation.  Space: O(number of distinct keys).

use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Bucket {
    count: u32,
    keys: HashSet<String>,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct AllOne {
    map: HashMap<String, usize>,
    buckets: Vec<Option<Bucket>>,
    head: Option<usize>,
    tail: Option<usize>,
    free: Vec<usize>,
}

impl AllOne {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            buckets: Vec::new(),
            head: None,
            tail: None,
            free: Vec::new(),
        }
    }

    fn alloc_bucket(&mut self, count: u32) -> usize {
        let bucket = Bucket {
            count,
            keys: HashSet::new(),
            prev: None,
            next: None,
        };
        if let Some(idx) = self.free.pop() {
            self.buckets[idx] = Some(bucket);
            idx
        } else {
            self.buckets.push(Some(bucket));
            self.buckets.len() - 1
        }
    }

    fn link_front(&mut self, idx: usize) {
        let old_head = self.head;
        {
            let bucket = self.buckets[idx].as_mut().unwrap();
            bucket.prev = None;
            bucket.next = old_head;
        }
        if let Some(head) = old_head {
            self.buckets[head].as_mut().unwrap().prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
        self.head = Some(idx);
    }

    fn link_after(&mut self, after: usize, idx: usize) {
        let old_next = self.buckets[after].as_ref().unwrap().next;
        {
            let bucket = self.buckets[idx].as_mut().unwrap();
            bucket.prev = Some(after);
            bucket.next = old_next;
        }
        self.buckets[after].as_mut().unwrap().next = Some(idx);
        if let Some(next) = old_next {
            self.buckets[next].as_mut().unwrap().prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
    }

    fn link_before(&mut self, before: usize, idx: usize) {
        let old_prev = self.buckets[before].as_ref().unwrap().prev;
        {
            let bucket = self.buckets[idx].as_mut().unwrap();
            bucket.prev = old_prev;
            bucket.next = Some(before);
        }
        self.buckets[before].as_mut().unwrap().prev = Some(idx);
        if let Some(prev) = old_prev {
            self.buckets[prev].as_mut().unwrap().next = Some(idx);
        } else {
            self.head = Some(idx);
        }
    }

    fn remove_bucket(&mut self, idx: usize) {
        let Some(bucket) = self.buckets[idx].take() else {
            return;
        };
        match bucket.prev {
            Some(prev) => self.buckets[prev].as_mut().unwrap().next = bucket.next,
            None => self.head = bucket.next,
        }
        match bucket.next {
            Some(next) => self.buckets[next].as_mut().unwrap().prev = bucket.prev,
            None => self.tail = bucket.prev,
        }
        self.free.push(idx);
    }

    pub fn inc(&mut self, key: String) {
        if let Some(&idx) = self.map.get(&key) {
            let cur = self.buckets[idx].as_ref().unwrap().count;
            let next_count = cur + 1;
            let target = match self.buckets[idx].as_ref().unwrap().next {
                Some(next) if self.buckets[next].as_ref().unwrap().count == next_count => next,
                _ => {
                    let new_idx = self.alloc_bucket(next_count);
                    self.link_after(idx, new_idx);
                    new_idx
                }
            };

            self.buckets[idx].as_mut().unwrap().keys.remove(&key);
            self.buckets[target]
                .as_mut()
                .unwrap()
                .keys
                .insert(key.clone());
            self.map.insert(key, target);

            if self.buckets[idx].as_ref().unwrap().keys.is_empty() {
                self.remove_bucket(idx);
            }
        } else {
            let target = match self.head {
                Some(head) if self.buckets[head].as_ref().unwrap().count == 1 => head,
                _ => {
                    let new_idx = self.alloc_bucket(1);
                    self.link_front(new_idx);
                    new_idx
                }
            };
            self.buckets[target]
                .as_mut()
                .unwrap()
                .keys
                .insert(key.clone());
            self.map.insert(key, target);
        }
    }

    pub fn dec(&mut self, key: String) {
        let Some(&idx) = self.map.get(&key) else {
            return;
        };
        let cur = self.buckets[idx].as_ref().unwrap().count;

        if cur == 1 {
            self.buckets[idx].as_mut().unwrap().keys.remove(&key);
            self.map.remove(&key);
        } else {
            let prev_count = cur - 1;
            let target = match self.buckets[idx].as_ref().unwrap().prev {
                Some(prev) if self.buckets[prev].as_ref().unwrap().count == prev_count => prev,
                _ => {
                    let new_idx = self.alloc_bucket(prev_count);
                    self.link_before(idx, new_idx);
                    new_idx
                }
            };

            self.buckets[idx].as_mut().unwrap().keys.remove(&key);
            self.buckets[target]
                .as_mut()
                .unwrap()
                .keys
                .insert(key.clone());
            self.map.insert(key, target);
        }

        if self.buckets[idx].as_ref().unwrap().keys.is_empty() {
            self.remove_bucket(idx);
        }
    }

    pub fn get_max_key(&self) -> String {
        self.tail
            .and_then(|idx| self.buckets[idx].as_ref())
            .and_then(|bucket| bucket.keys.iter().next())
            .cloned()
            .unwrap_or_default()
    }

    pub fn get_min_key(&self) -> String {
        self.head
            .and_then(|idx| self.buckets[idx].as_ref())
            .and_then(|bucket| bucket.keys.iter().next())
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_example() {
        let mut obj = AllOne::new();
        obj.inc("hello".to_string());
        obj.inc("hello".to_string());
        assert_eq!(obj.get_max_key(), "hello");
        assert_eq!(obj.get_min_key(), "hello");
        obj.inc("leet".to_string());
        assert_eq!(obj.get_max_key(), "hello");
        assert_eq!(obj.get_min_key(), "leet");
        obj.inc("leet".to_string());
        obj.inc("leet".to_string());
        assert_eq!(obj.get_max_key(), "leet");
        assert_eq!(obj.get_min_key(), "hello");
        obj.dec("leet".to_string());
        // hello and leet are tied at count 2; either may be returned.
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "hello" || max == "leet");
        assert!(min == "hello" || min == "leet");
        obj.dec("hello".to_string());
        obj.dec("leet".to_string());
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "hello" || max == "leet");
        assert!(min == "hello" || min == "leet");
    }

    #[test]
    fn ties_and_empty() {
        let mut obj = AllOne::new();
        assert_eq!(obj.get_max_key(), "");
        assert_eq!(obj.get_min_key(), "");

        obj.inc("a".to_string());
        obj.inc("b".to_string());
        let max = obj.get_max_key();
        let min = obj.get_min_key();
        assert!(max == "a" || max == "b");
        assert!(min == "a" || min == "b");

        obj.inc("a".to_string());
        assert_eq!(obj.get_max_key(), "a");
        assert_eq!(obj.get_min_key(), "b");

        obj.dec("a".to_string());
        obj.dec("b".to_string());
        assert_eq!(obj.get_max_key(), "a");
        assert_eq!(obj.get_min_key(), "a");

        obj.dec("a".to_string());
        assert_eq!(obj.get_max_key(), "");
        assert_eq!(obj.get_min_key(), "");
    }

    #[test]
    fn count_gaps() {
        let mut obj = AllOne::new();
        obj.inc("a".to_string());
        for _ in 0..4 {
            obj.inc("x".to_string());
        }
        // Counts are a=1, x=4 (gap at 2 and 3).
        obj.inc("a".to_string());
        assert_eq!(obj.get_min_key(), "a");
        assert_eq!(obj.get_max_key(), "x");
        // x moves to 3, filling the gap next to a=2.
        obj.dec("x".to_string());
        assert_eq!(obj.get_min_key(), "a");
        assert_eq!(obj.get_max_key(), "x");
        // Now both have count 2; order among ties is unspecified.
        obj.dec("x".to_string());
        let min = obj.get_min_key();
        let max = obj.get_max_key();
        assert!(min == "a" || min == "x");
        assert!(max == "a" || max == "x");
        // x drops to 1, a stays at 2.
        obj.dec("x".to_string());
        assert_eq!(obj.get_min_key(), "x");
        assert_eq!(obj.get_max_key(), "a");
    }
}
