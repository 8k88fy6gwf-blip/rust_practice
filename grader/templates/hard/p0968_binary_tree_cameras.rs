//! 968. Binary Tree Cameras (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0968_binary_tree_cameras.rs` and run: python3 grader/grade.py grade --track hard --problem p0968_binary_tree_cameras
use std::cell::RefCell;
use std::rc::Rc;
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}
impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        todo!()
    }
}
pub struct Solution;
fn dfs(node: &Option<Rc<RefCell<TreeNode>>>) -> (u8, i32) {
    todo!()
}
impl Solution {
    pub fn min_camera_cover(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}
