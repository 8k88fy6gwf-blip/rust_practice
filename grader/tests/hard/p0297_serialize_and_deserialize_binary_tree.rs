#[cfg(test)]
mod tests {
    use super::{Codec, TreeNode};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn tree(vals: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        if vals.is_empty() || vals[0].is_none() {
            return None;
        }
        let nodes: Vec<Option<Rc<RefCell<TreeNode>>>> = vals
            .iter()
            .map(|v| v.map(|x| Rc::new(RefCell::new(TreeNode::new(x)))))
            .collect();
        let root = nodes[0].clone();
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
        let left_chain = tree(
            &[Some(1), Some(2), None, Some(3), None, Some(4), None, Some(5)],
        );
        let data = codec.serialize(left_chain.clone());
        assert_eq!(codec.deserialize(data), left_chain);
        let negatives = tree(&[Some(-1), Some(-2), Some(-3)]);
        let data = codec.serialize(negatives.clone());
        assert_eq!(codec.deserialize(data), negatives);
    }
}
