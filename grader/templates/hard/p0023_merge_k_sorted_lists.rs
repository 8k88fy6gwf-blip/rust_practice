//! 23. Merge k Sorted Lists (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0023_merge_k_sorted_lists.rs` and run: python3 grader/grade.py grade --track hard --problem p0023_merge_k_sorted_lists
use std::cmp::Reverse;
use std::collections::BinaryHeap;
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}
impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        todo!()
    }
}
pub struct Solution;
impl Solution {
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        todo!()
    }
}
