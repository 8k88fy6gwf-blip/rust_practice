//! 25. Reverse Nodes in k-Group (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0025_reverse_nodes_in_k_group.rs` and run: python3 grader/grade.py grade --track hard --problem p0025_reverse_nodes_in_k_group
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
    pub fn reverse_k_group(
        mut head: Option<Box<ListNode>>,
        k: i32,
    ) -> Option<Box<ListNode>> {
        todo!()
    }
}
