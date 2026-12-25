fn build_bst(vals: &[i64]) -> Option<Box<TreeNode>> {
    let mut root = None;
    for &v in vals {
        bst_insert(&mut root, v);
    }
    root
}

#[test]
fn bst_insert_contains_and_inorder() {
    let root = build_bst(&[8, 3, 10, 1, 6, 14, 4, 7, 13, 6]);
    assert!(bst_contains(&root, 6));
    assert!(bst_contains(&root, 13));
    assert!(!bst_contains(&root, 9));
    assert_eq!(inorder_iterative(&root), vec![1, 3, 4, 6, 7, 8, 10, 13, 14]);
    assert!(is_valid_bst(&root));
}

#[test]
fn level_order_and_invalid_bst() {
    let mut root = build_bst(&[5, 3, 7, 2, 4, 8]);
    assert_eq!(
        level_order(&root),
        vec![vec![5], vec![3, 7], vec![2, 4, 8]]
    );
    // Break BST invariant deep in the left subtree.
    root.as_mut().unwrap().left.as_mut().unwrap().right.as_mut().unwrap().val = 6;
    assert!(!is_valid_bst(&root));
}

#[test]
fn lca_cases() {
    let root = build_bst(&[8, 3, 10, 1, 6, 14, 4, 7, 13]);
    assert_eq!(lca_binary_tree(&root, 4, 7), Some(6));
    assert_eq!(lca_binary_tree(&root, 1, 14), Some(8));
    assert_eq!(lca_binary_tree(&root, 3, 7), Some(3));
    assert_eq!(lca_binary_tree(&root, 4, 999), None);
    assert_eq!(lca_binary_tree(&root, 7, 7), Some(7));
}
