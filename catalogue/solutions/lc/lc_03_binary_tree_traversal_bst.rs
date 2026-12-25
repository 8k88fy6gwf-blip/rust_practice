//! LC-03: Binary Tree Traversal & BST Operations Suite.

use std::cmp::Ordering;
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    pub fn new(val: i64) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }
}

pub fn bst_insert(root: &mut Option<Box<TreeNode>>, val: i64) {
    let mut cur = root;
    while let Some(node) = cur {
        match val.cmp(&node.val) {
            Ordering::Less => cur = &mut node.left,
            Ordering::Greater => cur = &mut node.right,
            Ordering::Equal => return,
        }
    }
    *cur = Some(Box::new(TreeNode::new(val)));
}

pub fn bst_contains(root: &Option<Box<TreeNode>>, val: i64) -> bool {
    let mut cur = root.as_deref();
    while let Some(node) = cur {
        match val.cmp(&node.val) {
            Ordering::Equal => return true,
            Ordering::Less => cur = node.left.as_deref(),
            Ordering::Greater => cur = node.right.as_deref(),
        }
    }
    false
}

pub fn inorder_iterative(root: &Option<Box<TreeNode>>) -> Vec<i64> {
    let mut out = Vec::new();
    let mut stack: Vec<&TreeNode> = Vec::new();
    let mut cur = root.as_deref();
    while cur.is_some() || !stack.is_empty() {
        while let Some(node) = cur {
            stack.push(node);
            cur = node.left.as_deref();
        }
        let node = stack.pop().unwrap();
        out.push(node.val);
        cur = node.right.as_deref();
    }
    out
}

pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i64>> {
    let mut levels = Vec::new();
    let Some(start) = root.as_deref() else {
        return levels;
    };
    let mut q: VecDeque<&TreeNode> = VecDeque::new();
    q.push_back(start);
    while !q.is_empty() {
        let len = q.len();
        let mut level = Vec::with_capacity(len);
        for _ in 0..len {
            let node = q.pop_front().unwrap();
            level.push(node.val);
            if let Some(left) = node.left.as_deref() {
                q.push_back(left);
            }
            if let Some(right) = node.right.as_deref() {
                q.push_back(right);
            }
        }
        levels.push(level);
    }
    levels
}

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    fn check(node: Option<&TreeNode>, lo: Option<i64>, hi: Option<i64>) -> bool {
        let Some(n) = node else {
            return true;
        };
        if lo.is_some_and(|l| n.val <= l) || hi.is_some_and(|h| n.val >= h) {
            return false;
        }
        check(n.left.as_deref(), lo, Some(n.val)) && check(n.right.as_deref(), Some(n.val), hi)
    }
    check(root.as_deref(), None, None)
}

pub fn lca_binary_tree(root: &Option<Box<TreeNode>>, p: i64, q: i64) -> Option<i64> {
    fn dfs(node: Option<&TreeNode>, p: i64, q: i64) -> (bool, bool, Option<i64>) {
        let Some(n) = node else {
            return (false, false, None);
        };
        let (lp, lq, lans) = dfs(n.left.as_deref(), p, q);
        if lans.is_some() {
            return (true, true, lans);
        }
        let (rp, rq, rans) = dfs(n.right.as_deref(), p, q);
        if rans.is_some() {
            return (true, true, rans);
        }
        let found_p = lp || rp || n.val == p;
        let found_q = lq || rq || n.val == q;
        let ans = if found_p && found_q {
            Some(n.val)
        } else {
            None
        };
        (found_p, found_q, ans)
    }
    dfs(root.as_deref(), p, q).2
}
