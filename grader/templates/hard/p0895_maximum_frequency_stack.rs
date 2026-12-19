//! 895. Maximum Frequency Stack (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0895_maximum_frequency_stack.rs` and run: python3 grader/grade.py grade --track hard --problem p0895_maximum_frequency_stack
use std::collections::HashMap;
pub struct FreqStack {
    freq: HashMap<i32, usize>,
    groups: Vec<Vec<i32>>,
    max_freq: usize,
}
impl FreqStack {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, val: i32) {
        todo!()
    }
    pub fn pop(&mut self) -> i32 {
        todo!()
    }
}
impl Default for FreqStack {
    fn default() -> Self {
        todo!()
    }
}
