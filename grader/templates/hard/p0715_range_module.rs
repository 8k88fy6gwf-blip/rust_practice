//! 0715. Range Module (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0715_range_module.rs` and run: python3 grader/grade.py grade --track hard --problem p0715_range_module
use std::collections::BTreeMap;
pub struct RangeModule {
    intervals: BTreeMap<i32, i32>,
}
impl RangeModule {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_range(&mut self, left: i32, right: i32) {
        todo!()
    }
    pub fn query_range(&self, left: i32, right: i32) -> bool {
        todo!()
    }
    pub fn remove_range(&mut self, left: i32, right: i32) {
        todo!()
    }
}
