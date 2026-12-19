//! 295. Find Median from Data Stream (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0295_find_median_from_data_stream.rs` and run: python3 grader/grade.py grade --track hard --problem p0295_find_median_from_data_stream
use std::cmp::Reverse;
use std::collections::BinaryHeap;
pub struct MedianFinder {
    low: BinaryHeap<i32>,
    high: BinaryHeap<Reverse<i32>>,
}
impl Default for MedianFinder {
    fn default() -> Self {
        todo!()
    }
}
impl MedianFinder {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_num(&mut self, num: i32) {
        todo!()
    }
    pub fn find_median(&mut self) -> f64 {
        todo!()
    }
}
