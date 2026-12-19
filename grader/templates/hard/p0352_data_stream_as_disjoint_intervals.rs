//! 352. Data Stream as Disjoint Intervals (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0352_data_stream_as_disjoint_intervals.rs` and run: python3 grader/grade.py grade --track hard --problem p0352_data_stream_as_disjoint_intervals
use std::collections::BTreeMap;
use std::ops::Bound;
pub struct SummaryRanges {
    intervals: BTreeMap<i32, i32>,
}
impl SummaryRanges {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_num(&mut self, value: i32) {
        todo!()
    }
    pub fn get_intervals(&mut self) -> Vec<Vec<i32>> {
        todo!()
    }
}
impl Default for SummaryRanges {
    fn default() -> Self {
        todo!()
    }
}
