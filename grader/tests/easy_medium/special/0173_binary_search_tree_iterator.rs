#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {

        let root = Some(Box::new(TreeNode {
            val: 7,
            left: Some(Box::new(TreeNode::new(3))),
            right: Some(Box::new(TreeNode::new(15))),
        }));
        let mut it = BSTIterator::new(&root);
        assert_eq!(it.next(), 3);
        assert!(it.has_next());
        assert_eq!(it.next(), 7);
        assert_eq!(it.next(), 15);
        assert!(!it.has_next());
    }
}
