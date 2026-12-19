//! LeetCode 297. Serialize and Deserialize Binary Tree (Hard)
//!
//! Preorder traversal with `#` markers for null children, comma-separated.
//! serialize/deserialize are both O(n) time and O(n) space.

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

pub struct Codec;

impl Default for Codec {
    fn default() -> Self {
        Self::new()
    }
}

impl Codec {
    pub fn new() -> Self {
        Codec
    }

    pub fn serialize(&self, root: Option<Rc<RefCell<TreeNode>>>) -> String {
        fn go(node: &Option<Rc<RefCell<TreeNode>>>, out: &mut String) {
            if !out.is_empty() {
                out.push(',');
            }
            match node {
                Some(n) => {
                    let n = n.borrow();
                    out.push_str(&n.val.to_string());
                    go(&n.left, out);
                    go(&n.right, out);
                }
                None => out.push('#'),
            }
        }
        let mut out = String::new();
        go(&root, &mut out);
        out
    }

    pub fn deserialize(&self, data: String) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(tokens: &[&str], idx: &mut usize) -> Option<Rc<RefCell<TreeNode>>> {
            if *idx >= tokens.len() {
                return None;
            }
            let tok = tokens[*idx];
            *idx += 1;
            if tok == "#" {
                return None;
            }
            let val: i32 = tok.parse().ok()?;
            let node = Rc::new(RefCell::new(TreeNode::new(val)));
            let left = build(tokens, idx);
            let right = build(tokens, idx);
            {
                let mut nb = node.borrow_mut();
                nb.left = left;
                nb.right = right;
            }
            Some(node)
        }
        let tokens: Vec<&str> = data.split(',').collect();
        let mut idx = 0;
        build(&tokens, &mut idx)
    }
}

#[cfg(test)]
mod tests {
    use super::{Codec, TreeNode};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn tree(vals: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        // Builds by level order, skipping nulls in input.
        if vals.is_empty() || vals[0].is_none() {
            return None;
        }
        let nodes: Vec<Option<Rc<RefCell<TreeNode>>>> = vals
            .iter()
            .map(|v| v.map(|x| Rc::new(RefCell::new(TreeNode::new(x)))))
            .collect();
        let root = nodes[0].clone();
        // Use a queue of node slots for BFS linking.
        use std::collections::VecDeque;
        let mut q: VecDeque<Option<Rc<RefCell<TreeNode>>>> = VecDeque::new();
        q.push_back(root.clone());
        let mut i = 1;
        while let Some(cur) = q.pop_front() {
            if let Some(cur) = cur {
                if i < nodes.len() {
                    let left = nodes[i].clone();
                    cur.borrow_mut().left = left.clone();
                    q.push_back(left);
                    i += 1;
                }
                if i < nodes.len() {
                    let right = nodes[i].clone();
                    cur.borrow_mut().right = right.clone();
                    q.push_back(right);
                    i += 1;
                }
            }
        }
        root
    }

    #[test]
    fn example_1() {
        let codec = Codec::new();
        let root = tree(&[Some(1), Some(2), Some(3), None, None, Some(4), Some(5)]);
        let data = codec.serialize(root.clone());
        let back = codec.deserialize(data);
        assert_eq!(back, root);
    }

    #[test]
    fn edge_cases() {
        let codec = Codec::new();
        assert_eq!(codec.deserialize(codec.serialize(None)), None);

        let single = tree(&[Some(42)]);
        let data = codec.serialize(single.clone());
        assert_eq!(codec.deserialize(data), single);

        let left_chain = tree(&[
            Some(1),
            Some(2),
            None,
            Some(3),
            None,
            Some(4),
            None,
            Some(5),
        ]);
        let data = codec.serialize(left_chain.clone());
        assert_eq!(codec.deserialize(data), left_chain);

        // Negative values.
        let negatives = tree(&[Some(-1), Some(-2), Some(-3)]);
        let data = codec.serialize(negatives.clone());
        assert_eq!(codec.deserialize(data), negatives);
    }
}
