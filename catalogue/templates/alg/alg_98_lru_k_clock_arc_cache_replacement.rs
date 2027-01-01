//! Starter for LRU-K, CLOCK, and ARC caches.
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone)]
pub struct LruKCache { capacity: usize, k: usize, clock: u64, entries: HashMap<u64, (u64, VecDeque<u64>)>, pub evictions: usize }
impl LruKCache {
    pub fn new(capacity: usize, k: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn get(&mut self, key: u64) -> Option<u64> { todo!() }
    pub fn put(&mut self, key: u64, value: u64) { todo!() }
    pub fn contains(&self, key: u64) -> bool { todo!() }
    pub fn kth_access(&self, key: u64) -> Option<u64> { todo!() }
}

#[derive(Debug, Clone)]
pub struct ClockCache { capacity: usize, slots: Vec<(Option<u64>, u64, bool)>, index: HashMap<u64, usize>, hand: usize, pub evictions: usize }
impl ClockCache {
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn get(&mut self, key: u64) -> Option<u64> { todo!() }
    pub fn put(&mut self, key: u64, value: u64) { todo!() }
    pub fn contains(&self, key: u64) -> bool { todo!() }
}

#[derive(Debug, Clone)]
pub struct ArcCache {
    capacity: usize, t1: VecDeque<u64>, t2: VecDeque<u64>, b1: VecDeque<u64>, b2: VecDeque<u64>,
    cache: HashMap<u64, u64>, pub p: usize, pub hits: usize, pub misses: usize,
}
impl ArcCache {
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn get(&mut self, key: u64) -> Option<u64> { todo!() }
    pub fn put(&mut self, key: u64, value: u64) { todo!() }
    pub fn ghost_sizes(&self) -> (usize, usize) { todo!() }
    pub fn contains(&self, key: u64) -> bool { todo!() }
}
