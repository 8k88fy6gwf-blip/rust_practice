//! LeetCode 968. Binary Tree Cameras (Hard)
//!
//! Greedy bottom-up DFS. Each subtree reports one of three states: uncovered
//! (needs a camera on its parent), covered, or has a camera. A node places a
//! camera exactly when one of its children is uncovered; otherwise it is
//! covered if a child has a camera. A root left uncovered needs one camera.
//! Time O(n), space O(h) recursion depth.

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
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

pub struct Solution;

// 0 = not covered, needs parent camera
// 1 = covered, no camera here
// 2 = has a camera
fn dfs(node: &Option<Rc<RefCell<TreeNode>>>) -> (u8, i32) {
    let Some(node) = node else {
        return (1, 0);
    };
    let node = node.borrow();
    let (left_state, left_count) = dfs(&node.left);
    let (right_state, right_count) = dfs(&node.right);
    let count = left_count + right_count;

    if left_state == 0 || right_state == 0 {
        (2, count + 1)
    } else if left_state == 2 || right_state == 2 {
        (1, count)
    } else {
        (0, count)
    }
}

impl Solution {
    pub fn min_camera_cover(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let (state, count) = dfs(&root);
        count + if state == 0 { 1 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(
        val: i32,
        left: Option<Rc<RefCell<TreeNode>>>,
        right: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
    }

    #[test]
    fn leetcode_examples() {
        // [0,0,null,0,0]
        let root = node(
            0,
            node(0, node(0, None, None), node(0, None, None)),
            None,
        );
        assert_eq!(Solution::min_camera_cover(root), 1);

        // [0,0,null,0,null,0,null,null,0]
        let root = node(
            0,
            node(
                0,
                node(0, node(0, None, node(0, None, None)), None),
                None,
            ),
            None,
        );
        assert_eq!(Solution::min_camera_cover(root), 2);
    }

    #[test]
    fn empty_single_and_chain_trees() {
        assert_eq!(Solution::min_camera_cover(None), 0);
        assert_eq!(Solution::min_camera_cover(node(0, None, None)), 1);

        // Chain of four nodes: two cameras suffice.
        let chain = node(
            0,
            node(0, node(0, node(0, None, None), None), None),
            None,
        );
        assert_eq!(Solution::min_camera_cover(chain), 2);
    }
}
