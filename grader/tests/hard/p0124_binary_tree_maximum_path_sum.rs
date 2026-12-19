#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    fn build_tree(level: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        let root_val = match level.first() {
            Some(Some(value)) => *value,
            _ => return None,
        };
        let root = Rc::new(RefCell::new(TreeNode::new(root_val)));
        let mut queue = VecDeque::new();
        queue.push_back(Rc::clone(&root));
        let mut i = 1;
        while i < level.len() {
            let Some(node) = queue.pop_front() else {
                break;
            };
            if let Some(value) = level[i] {
                let left = Rc::new(RefCell::new(TreeNode::new(value)));
                node.borrow_mut().left = Some(Rc::clone(&left));
                queue.push_back(left);
            }
            i += 1;
            if i < level.len() {
                if let Some(value) = level[i] {
                    let right = Rc::new(RefCell::new(TreeNode::new(value)));
                    node.borrow_mut().right = Some(Rc::clone(&right));
                    queue.push_back(right);
                }
                i += 1;
            }
        }
        Some(root)
    }
    #[test]
    fn example_1() {
        let root = build_tree(&[Some(1), Some(2), Some(3)]);
        assert_eq!(Solution::max_path_sum(root), 6);
    }
    #[test]
    fn example_2() {
        let root = build_tree(
            &[Some(-10), Some(9), Some(20), None, None, Some(15), Some(7)],
        );
        assert_eq!(Solution::max_path_sum(root), 42);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_path_sum(None), 0);
        assert_eq!(Solution::max_path_sum(build_tree(& [Some(- 3)])), - 3);
        assert_eq!(
            Solution::max_path_sum(build_tree(& [Some(- 1), Some(- 2), Some(- 3)])), - 1
        );
        assert_eq!(Solution::max_path_sum(build_tree(& [Some(2), Some(- 1), None])), 2);
        assert_eq!(
            Solution::max_path_sum(build_tree(& [Some(5), Some(4), Some(8), Some(11),
            None, Some(13), Some(4), Some(7), Some(2), None, None, None, Some(1),])), 48
        );
    }
}
