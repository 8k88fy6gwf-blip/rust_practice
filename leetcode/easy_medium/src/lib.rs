#![allow(
    clippy::bool_assert_comparison,
    clippy::needless_lifetimes,
    clippy::needless_range_loop,
    clippy::ptr_arg,
    clippy::question_mark,
    clippy::should_implement_trait,
    clippy::unnecessary_cast,
    clippy::unnecessary_sort_by
)]

//! Runnable Rust solutions for every problem in `EASY_MEDIUM_LADDER.md`.
//!
//! Organized by topic module. Shared `ListNode`/`TreeNode` types live here.
//! Run with `cargo test` from `leetcode/easy_medium`.

pub mod arrays;
pub mod backtrack_bit_math;
pub mod design;
pub mod dp;
pub mod graphs;
pub mod heaps_intervals;
pub mod linked;
pub mod strings_stack;
pub mod trees;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        ListNode { val, next: None }
    }

    pub fn from_vec(values: &[i32]) -> Option<Box<ListNode>> {
        let mut head: Option<Box<ListNode>> = None;
        for &v in values.iter().rev() {
            head = Some(Box::new(ListNode { val: v, next: head }));
        }
        head
    }

    pub fn to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(mut node) = head {
            out.push(node.val);
            head = node.next.take();
        }
        out
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }

    /// Build a tree from LeetCode level-order representation (`None` = null).
    pub fn from_level_order(values: &[Option<i32>]) -> Option<Box<TreeNode>> {
        if values.is_empty() || values[0].is_none() {
            return None;
        }
        use std::collections::VecDeque;
        let mut root = Box::new(TreeNode::new(values[0].unwrap()));
        let mut q: VecDeque<*mut TreeNode> = VecDeque::new();
        q.push_back(&mut *root as *mut TreeNode);
        let mut i = 1;
        while i < values.len() {
            let parent = q.pop_front()?;
            if let Some(v) = values[i] {
                // SAFETY: pointers refer to nodes owned by `root`, popped in BFS order,
                // and we never alias two mutable accesses at once.
                unsafe {
                    let node = Box::new(TreeNode::new(v));
                    (*parent).left = Some(node);
                    q.push_back((*parent).left.as_mut().unwrap().as_mut() as *mut TreeNode);
                }
            }
            i += 1;
            if i < values.len() {
                if let Some(v) = values[i] {
                    unsafe {
                        let node = Box::new(TreeNode::new(v));
                        (*parent).right = Some(node);
                        q.push_back((*parent).right.as_mut().unwrap().as_mut() as *mut TreeNode);
                    }
                }
                i += 1;
            }
        }
        Some(root)
    }
}
