//! 460. LFU Cache (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0460_lfu_cache.rs` and run: python3 grader/grade.py grade --track hard --problem p0460_lfu_cache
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
        todo!()
    }
    fn allocate(&mut self, key: i32, value: i32) -> usize {
        todo!()
    }
    fn push_back(&mut self, freq: u32, idx: usize) {
        todo!()
    }
    fn unlink(&mut self, idx: usize) -> u32 {
        todo!()
    }
    fn touch(&mut self, idx: usize) {
        todo!()
    }
    pub fn get(&mut self, key: i32) -> i32 {
        todo!()
    }
    pub fn put(&mut self, key: i32, value: i32) {
        todo!()
    }
}
