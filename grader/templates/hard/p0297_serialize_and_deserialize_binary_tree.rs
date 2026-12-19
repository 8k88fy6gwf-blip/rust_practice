//! 297. Serialize and Deserialize Binary Tree (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0297_serialize_and_deserialize_binary_tree.rs` and run: python3 grader/grade.py grade --track hard --problem p0297_serialize_and_deserialize_binary_tree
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
pub struct Codec;
impl Default for Codec {
    fn default() -> Self {
        todo!()
    }
}
impl Codec {
    pub fn new() -> Self {
        todo!()
    }
    pub fn serialize(&self, root: Option<Rc<RefCell<TreeNode>>>) -> String {
        todo!()
    }
    pub fn deserialize(&self, data: String) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}
