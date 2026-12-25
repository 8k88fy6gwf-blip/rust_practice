//! LC-03: Binary Tree Traversal & BST Operations Suite.
//!
//! Pure-`std` binary tree and BST algorithms over `Option<Box<TreeNode>>`.

/// Owned binary tree node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    /// Construct a leaf node holding `val`.
    pub fn new(val: i64) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }
}

/// Insert `val` into a Binary Search Tree (ignoring duplicates).
pub fn bst_insert(root: &mut Option<Box<TreeNode>>, val: i64) {
    let _ = (root, val);
    todo!()
}

/// Return `true` if `val` is present in the Binary Search Tree.
pub fn bst_contains(root: &Option<Box<TreeNode>>, val: i64) -> bool {
    let _ = (root, val);
    todo!()
}

/// Iterative inorder traversal (left, root, right) using an explicit stack.
pub fn inorder_iterative(root: &Option<Box<TreeNode>>) -> Vec<i64> {
    let _ = root;
    todo!()
}

/// Level-order BFS traversal grouped by depth.
pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i64>> {
    let _ = root;
    todo!()
}

/// Validate strict BST ordering invariants across the entire tree.
pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    let _ = root;
    todo!()
}

/// Return the value of the lowest common ancestor of nodes `p` and `q` in a
/// binary tree with unique node values, or `None` if either target is missing.
pub fn lca_binary_tree(root: &Option<Box<TreeNode>>, p: i64, q: i64) -> Option<i64> {
    let _ = (root, p, q);
    todo!()
}
