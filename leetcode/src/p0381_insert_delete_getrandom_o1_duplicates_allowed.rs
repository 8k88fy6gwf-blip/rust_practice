//! LeetCode 381. Insert Delete GetRandom O(1) - Duplicates allowed (Hard)
//!
//! Keep values in a dense array and a map from value to the set of array
//! indices holding it. Removal swaps the element with the last one in O(1).
//! `get_random` uses a deterministic xorshift generator stored in a `Cell` so
//! it can keep `&self` while sampling uniformly from the array.
//! Expected time O(1) per operation, space O(n).

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

pub struct RandomizedCollection {
    vals: Vec<i32>,
    positions: HashMap<i32, HashSet<usize>>,
    rng: Cell<u64>,
}

impl RandomizedCollection {
    pub fn new() -> Self {
        Self {
            vals: Vec::new(),
            positions: HashMap::new(),
            rng: Cell::new(0x9E37_79B9_7F4A_7C15),
        }
    }

    pub fn insert(&mut self, val: i32) -> bool {
        let idx = self.vals.len();
        self.vals.push(val);
        let set = self.positions.entry(val).or_default();
        let was_absent = set.is_empty();
        set.insert(idx);
        was_absent
    }

    pub fn remove(&mut self, val: i32) -> bool {
        let idx = match self
            .positions
            .get(&val)
            .and_then(|s| s.iter().next().copied())
        {
            Some(i) => i,
            None => return false,
        };

        {
            let set = self.positions.get_mut(&val).unwrap();
            set.remove(&idx);
            if set.is_empty() {
                self.positions.remove(&val);
            }
        }

        let last_idx = self.vals.len() - 1;
        if idx != last_idx {
            let last_val = self.vals[last_idx];
            self.vals[idx] = last_val;
            let set = self.positions.get_mut(&last_val).unwrap();
            set.remove(&last_idx);
            set.insert(idx);
        }
        self.vals.pop();
        true
    }

    pub fn get_random(&self) -> i32 {
        let mut x = self.rng.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng.set(x);
        let mixed = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let idx = ((mixed >> 32) % self.vals.len() as u64) as usize;
        self.vals[idx]
    }
}

impl Default for RandomizedCollection {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_example() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(1));
        assert!(!c.insert(1));
        assert!(c.insert(2));
        for _ in 0..50 {
            let v = c.get_random();
            assert!(v == 1 || v == 2);
        }
        assert!(c.remove(1));
        for _ in 0..50 {
            let v = c.get_random();
            assert!(v == 1 || v == 2);
        }
        assert!(c.remove(2));
        assert_eq!(c.get_random(), 1);
        assert!(c.remove(1));
        assert!(!c.remove(1));
    }

    #[test]
    fn duplicates_removal_and_membership() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(1));
        assert!(c.insert(2));
        assert!(!c.insert(2));
        assert!(c.insert(3));
        assert!(c.remove(2));
        assert!(c.remove(2));
        assert!(!c.remove(2));

        let mut seen = [false; 4];
        for _ in 0..1000 {
            let v = c.get_random();
            assert!(v == 1 || v == 3);
            seen[v as usize] = true;
        }
        assert!(seen[1] && seen[3]);
        assert!(c.remove(1));
        assert!(c.remove(3));
        assert!(!c.remove(1));
    }

    #[test]
    fn duplicate_of_last_element_removed() {
        let mut c = RandomizedCollection::new();
        assert!(c.insert(7));
        assert!(!c.insert(7));
        assert!(c.remove(7));
        assert_eq!(c.get_random(), 7);
        assert!(c.remove(7));
        assert!(!c.remove(7));
        assert!(c.insert(5));
        assert_eq!(c.get_random(), 5);
    }
}
