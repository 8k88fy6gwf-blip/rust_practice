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
        let root = node(0, node(0, node(0, None, None), node(0, None, None)), None);
        assert_eq!(Solution::min_camera_cover(root), 1);
        let root = node(
            0,
            node(0, node(0, node(0, None, node(0, None, None)), None), None),
            None,
        );
        assert_eq!(Solution::min_camera_cover(root), 2);
    }
    #[test]
    fn empty_single_and_chain_trees() {
        assert_eq!(Solution::min_camera_cover(None), 0);
        assert_eq!(Solution::min_camera_cover(node(0, None, None)), 1);
        let chain = node(0, node(0, node(0, node(0, None, None), None), None), None);
        assert_eq!(Solution::min_camera_cover(chain), 2);
    }
}
