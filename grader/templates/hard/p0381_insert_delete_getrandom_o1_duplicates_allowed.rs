//! 381. Insert Delete GetRandom O(1) - Duplicates allowed (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0381_insert_delete_getrandom_o1_duplicates_allowed.rs` and run: python3 grader/grade.py grade --track hard --problem p0381_insert_delete_getrandom_o1_duplicates_allowed
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
pub struct RandomizedCollection {
    vals: Vec<i32>,
    positions: HashMap<i32, HashSet<usize>>,
    rng: Cell<u64>,
}
impl RandomizedCollection {
    pub fn new() -> Self {
        todo!()
    }
    pub fn insert(&mut self, val: i32) -> bool {
        todo!()
    }
    pub fn remove(&mut self, val: i32) -> bool {
        todo!()
    }
    pub fn get_random(&self) -> i32 {
        todo!()
    }
}
impl Default for RandomizedCollection {
    fn default() -> Self {
        todo!()
    }
}
