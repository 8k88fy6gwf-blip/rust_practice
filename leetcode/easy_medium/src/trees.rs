//! Binary tree & BST problems.

use crate::TreeNode;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

pub fn inorder_traversal(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack = Vec::new();
    let mut cur = root.as_deref();
    while cur.is_some() || !stack.is_empty() {
        while let Some(n) = cur {
            stack.push(n);
            cur = n.left.as_deref();
        }
        let n = stack.pop().unwrap();
        out.push(n.val);
        cur = n.right.as_deref();
    }
    out
}

pub fn preorder_traversal(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<&TreeNode> = Vec::new();
    if let Some(n) = root.as_deref() {
        stack.push(n);
    }
    while let Some(n) = stack.pop() {
        out.push(n.val);
        if let Some(r) = n.right.as_deref() {
            stack.push(r);
        }
        if let Some(l) = n.left.as_deref() {
            stack.push(l);
        }
    }
    out
}

pub fn postorder_traversal(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<(&TreeNode, bool)> = Vec::new();
    if let Some(n) = root.as_deref() {
        stack.push((n, false));
    }
    while let Some((n, visited)) = stack.pop() {
        if visited {
            out.push(n.val);
        } else {
            stack.push((n, true));
            if let Some(r) = n.right.as_deref() {
                stack.push((r, false));
            }
            if let Some(l) = n.left.as_deref() {
                stack.push((l, false));
            }
        }
    }
    out
}

pub fn is_same_tree(a: &Option<Box<TreeNode>>, b: &Option<Box<TreeNode>>) -> bool {
    match (a.as_deref(), b.as_deref()) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.val == y.val && is_same_tree(&x.left, &y.left) && is_same_tree(&x.right, &y.right)
        }
        _ => false,
    }
}

pub fn is_symmetric(root: &Option<Box<TreeNode>>) -> bool {
    fn mirror(a: &Option<Box<TreeNode>>, b: &Option<Box<TreeNode>>) -> bool {
        match (a.as_deref(), b.as_deref()) {
            (None, None) => true,
            (Some(x), Some(y)) => {
                x.val == y.val && mirror(&x.left, &y.right) && mirror(&x.right, &y.left)
            }
            _ => false,
        }
    }
    root.as_deref().is_none_or(|n| mirror(&n.left, &n.right))
}

pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let Some(r) = root.as_deref() else { return out };
    let mut q = VecDeque::from([r]);
    while !q.is_empty() {
        let mut level = Vec::new();
        for _ in 0..q.len() {
            let n = q.pop_front().unwrap();
            level.push(n.val);
            if let Some(l) = n.left.as_deref() {
                q.push_back(l);
            }
            if let Some(r) = n.right.as_deref() {
                q.push_back(r);
            }
        }
        out.push(level);
    }
    out
}

pub fn zigzag_level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i32>> {
    let mut out = level_order(root);
    for (i, level) in out.iter_mut().enumerate() {
        if i % 2 == 1 {
            level.reverse();
        }
    }
    out
}

pub fn max_depth(root: &Option<Box<TreeNode>>) -> i32 {
    root.as_deref()
        .map_or(0, |n| 1 + max_depth(&n.left).max(max_depth(&n.right)))
}

pub fn build_tree_pre_in(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Box<TreeNode>> {
    fn build(
        pre: &[i32],
        pre_idx: &mut usize,
        in_lo: usize,
        in_hi: usize,
        pos: &HashMap<i32, usize>,
    ) -> Option<Box<TreeNode>> {
        if in_lo >= in_hi {
            return None;
        }
        let val = pre[*pre_idx];
        *pre_idx += 1;
        let mid = pos[&val];
        let left = build(pre, pre_idx, in_lo, mid, pos);
        let right = build(pre, pre_idx, mid + 1, in_hi, pos);
        Some(Box::new(TreeNode { val, left, right }))
    }
    if preorder.is_empty() {
        return None;
    }
    let pos: HashMap<i32, usize> = inorder.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let mut idx = 0;
    build(&preorder, &mut idx, 0, inorder.len(), &pos)
}

pub fn build_tree_in_post(inorder: Vec<i32>, postorder: Vec<i32>) -> Option<Box<TreeNode>> {
    fn build(
        post: &[i32],
        post_idx: &mut i32,
        in_lo: usize,
        in_hi: usize,
        pos: &HashMap<i32, usize>,
    ) -> Option<Box<TreeNode>> {
        if in_lo >= in_hi || *post_idx < 0 {
            return None;
        }
        let val = post[*post_idx as usize];
        *post_idx -= 1;
        let mid = pos[&val];
        let right = build(post, post_idx, mid + 1, in_hi, pos);
        let left = build(post, post_idx, in_lo, mid, pos);
        Some(Box::new(TreeNode { val, left, right }))
    }
    if inorder.is_empty() {
        return None;
    }
    let pos: HashMap<i32, usize> = inorder.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let mut idx = postorder.len() as i32 - 1;
    build(&postorder, &mut idx, 0, inorder.len(), &pos)
}

pub fn sorted_array_to_bst(nums: &[i32]) -> Option<Box<TreeNode>> {
    if nums.is_empty() {
        return None;
    }
    let mid = nums.len() / 2;
    Some(Box::new(TreeNode {
        val: nums[mid],
        left: sorted_array_to_bst(&nums[..mid]),
        right: sorted_array_to_bst(&nums[mid + 1..]),
    }))
}

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    fn check(n: &Option<Box<TreeNode>>, lo: i64, hi: i64) -> bool {
        match n.as_deref() {
            None => true,
            Some(node) => {
                let v = i64::from(node.val);
                v > lo && v < hi && check(&node.left, lo, v) && check(&node.right, v, hi)
            }
        }
    }
    check(root, i64::MIN, i64::MAX)
}

pub fn is_balanced(root: &Option<Box<TreeNode>>) -> bool {
    fn height(n: &Option<Box<TreeNode>>) -> i32 {
        match n.as_deref() {
            None => 0,
            Some(node) => {
                let l = height(&node.left);
                let r = height(&node.right);
                if l == -1 || r == -1 || (l - r).abs() > 1 {
                    -1
                } else {
                    1 + l.max(r)
                }
            }
        }
    }
    height(root) != -1
}

pub fn has_path_sum(root: &Option<Box<TreeNode>>, target_sum: i32) -> bool {
    match root.as_deref() {
        None => false,
        Some(n) if n.left.is_none() && n.right.is_none() => n.val == target_sum,
        Some(n) => {
            let rem = target_sum - n.val;
            has_path_sum(&n.left, rem) || has_path_sum(&n.right, rem)
        }
    }
}

pub fn path_sum(root: &Option<Box<TreeNode>>, target_sum: i32) -> Vec<Vec<i32>> {
    fn dfs(n: &TreeNode, rem: i32, path: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        path.push(n.val);
        if n.left.is_none() && n.right.is_none() {
            if rem == n.val {
                out.push(path.clone());
            }
        } else {
            let rem = rem - n.val;
            if let Some(l) = n.left.as_deref() {
                dfs(l, rem, path, out);
            }
            if let Some(r) = n.right.as_deref() {
                dfs(r, rem, path, out);
            }
        }
        path.pop();
    }
    let mut out = Vec::new();
    if let Some(r) = root.as_deref() {
        dfs(r, target_sum, &mut Vec::new(), &mut out);
    }
    out
}

pub fn flatten(root: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    let mut vals = Vec::new();
    fn pre(n: &TreeNode, out: &mut Vec<i32>) {
        out.push(n.val);
        if let Some(l) = n.left.as_deref() {
            pre(l, out);
        }
        if let Some(r) = n.right.as_deref() {
            pre(r, out);
        }
    }
    let mut cur = root;
    if let Some(r) = cur.as_deref() {
        pre(r, &mut vals);
    }
    drop(cur.take());
    let mut head: Option<Box<TreeNode>> = None;
    for &v in vals.iter().rev() {
        head = Some(Box::new(TreeNode {
            val: v,
            left: None,
            right: head,
        }));
    }
    head
}

#[derive(Debug)]
pub struct NextNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<NextNode>>>,
    pub right: Option<Rc<RefCell<NextNode>>>,
    pub next: Option<Rc<RefCell<NextNode>>>,
}

pub fn connect_next(root: Option<Rc<RefCell<NextNode>>>) -> Option<Rc<RefCell<NextNode>>> {
    let Some(r) = root.clone() else { return None };
    let mut q = VecDeque::from([r]);
    while !q.is_empty() {
        let len = q.len();
        let mut prev: Option<Rc<RefCell<NextNode>>> = None;
        for _ in 0..len {
            let node = q.pop_front().unwrap();
            if let Some(p) = &prev {
                p.borrow_mut().next = Some(node.clone());
            }
            prev = Some(node.clone());
            let b = node.borrow();
            if let Some(l) = b.left.clone() {
                q.push_back(l);
            }
            if let Some(r) = b.right.clone() {
                q.push_back(r);
            }
        }
    }
    root
}

pub struct BSTIterator {
    vals: Vec<i32>,
    idx: usize,
}

impl BSTIterator {
    pub fn new(root: &Option<Box<TreeNode>>) -> Self {
        Self {
            vals: inorder_traversal(root),
            idx: 0,
        }
    }
    pub fn next(&mut self) -> i32 {
        let v = self.vals[self.idx];
        self.idx += 1;
        v
    }
    pub fn has_next(&self) -> bool {
        self.idx < self.vals.len()
    }
}

pub fn right_side_view(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    level_order(root)
        .into_iter()
        .filter_map(|l| l.last().copied())
        .collect()
}

pub fn invert_tree(root: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    root.map(|mut n| {
        let l = invert_tree(n.left.take());
        let r = invert_tree(n.right.take());
        n.left = r;
        n.right = l;
        n
    })
}

pub fn kth_smallest(root: &Option<Box<TreeNode>>, k: i32) -> i32 {
    inorder_traversal(root)[k as usize - 1]
}

pub fn lowest_common_ancestor_bst(root: &Option<Box<TreeNode>>, p: i32, q: i32) -> i32 {
    let mut cur = root.as_deref();
    while let Some(n) = cur {
        if p < n.val && q < n.val {
            cur = n.left.as_deref();
        } else if p > n.val && q > n.val {
            cur = n.right.as_deref();
        } else {
            return n.val;
        }
    }
    0
}

pub fn lowest_common_ancestor<'a>(
    root: &'a Option<Box<TreeNode>>,
    p: i32,
    q: i32,
) -> Option<&'a TreeNode> {
    let n = root.as_deref()?;
    if n.val == p || n.val == q {
        return Some(n);
    }
    let l = lowest_common_ancestor(&n.left, p, q);
    let r = lowest_common_ancestor(&n.right, p, q);
    if l.is_some() && r.is_some() {
        Some(n)
    } else {
        l.or(r)
    }
}

pub fn binary_tree_paths(root: &Option<Box<TreeNode>>) -> Vec<String> {
    fn dfs(n: &TreeNode, path: &mut Vec<i32>, out: &mut Vec<String>) {
        path.push(n.val);
        if n.left.is_none() && n.right.is_none() {
            out.push(
                path.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("->"),
            );
        } else {
            if let Some(l) = n.left.as_deref() {
                dfs(l, path, out);
            }
            if let Some(r) = n.right.as_deref() {
                dfs(r, path, out);
            }
        }
        path.pop();
    }
    let mut out = Vec::new();
    if let Some(r) = root.as_deref() {
        dfs(r, &mut Vec::new(), &mut out);
    }
    out
}

pub fn path_sum_iii(root: &Option<Box<TreeNode>>, target_sum: i32) -> i32 {
    fn dfs(n: &TreeNode, prefix: i64, target: i64, counts: &mut HashMap<i64, i32>) -> i32 {
        let cur = prefix + i64::from(n.val);
        let mut ans = *counts.get(&(cur - target)).unwrap_or(&0);
        *counts.entry(cur).or_insert(0) += 1;
        if let Some(l) = n.left.as_deref() {
            ans += dfs(l, cur, target, counts);
        }
        if let Some(r) = n.right.as_deref() {
            ans += dfs(r, cur, target, counts);
        }
        *counts.get_mut(&cur).unwrap() -= 1;
        ans
    }
    let mut counts = HashMap::new();
    counts.insert(0, 1);
    root.as_deref()
        .map_or(0, |r| dfs(r, 0, i64::from(target_sum), &mut counts))
}

pub fn diameter_of_binary_tree(root: &Option<Box<TreeNode>>) -> i32 {
    fn height(n: &Option<Box<TreeNode>>, best: &mut i32) -> i32 {
        match n.as_deref() {
            None => 0,
            Some(node) => {
                let l = height(&node.left, best);
                let r = height(&node.right, best);
                *best = (*best).max(l + r);
                1 + l.max(r)
            }
        }
    }
    let mut best = 0;
    height(root, &mut best);
    best
}

pub fn is_subtree(root: &Option<Box<TreeNode>>, sub_root: &Option<Box<TreeNode>>) -> bool {
    fn same(a: &Option<Box<TreeNode>>, b: &Option<Box<TreeNode>>) -> bool {
        match (a.as_deref(), b.as_deref()) {
            (None, None) => true,
            (Some(x), Some(y)) => {
                x.val == y.val && same(&x.left, &y.left) && same(&x.right, &y.right)
            }
            _ => false,
        }
    }
    match root.as_deref() {
        None => sub_root.is_none(),
        Some(n) => {
            same(root, sub_root) || is_subtree(&n.left, sub_root) || is_subtree(&n.right, sub_root)
        }
    }
}

pub fn width_of_binary_tree(root: &Option<Box<TreeNode>>) -> i32 {
    let Some(r) = root.as_deref() else { return 0 };
    let mut best = 1i64;
    let mut q: VecDeque<(&TreeNode, i64)> = VecDeque::from([(r, 0)]);
    while !q.is_empty() {
        let len = q.len();
        let mut first = 0i64;
        let mut last = 0i64;
        for i in 0..len {
            let (n, idx) = q.pop_front().unwrap();
            if i == 0 {
                first = idx;
            }
            if i == len - 1 {
                last = idx;
            }
            if let Some(l) = n.left.as_deref() {
                q.push_back((l, idx * 2));
            }
            if let Some(r) = n.right.as_deref() {
                q.push_back((r, idx * 2 + 1));
            }
        }
        best = best.max(last - first + 1);
    }
    best as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t1() -> Option<Box<TreeNode>> {
        TreeNode::from_level_order(&[Some(3), Some(9), Some(20), None, None, Some(15), Some(7)])
    }
    fn t2() -> Option<Box<TreeNode>> {
        TreeNode::from_level_order(&[Some(1), Some(2), Some(3), None, None, Some(4), Some(5)])
    }
    fn bst() -> Option<Box<TreeNode>> {
        TreeNode::from_level_order(&[
            Some(5),
            Some(3),
            Some(8),
            Some(2),
            Some(4),
            Some(7),
            Some(9),
        ])
    }

    #[test]
    fn traversals_and_basics() {
        assert_eq!(inorder_traversal(&t1()), vec![9, 3, 15, 20, 7]);
        assert_eq!(preorder_traversal(&t1()), vec![3, 9, 20, 15, 7]);
        assert_eq!(postorder_traversal(&t1()), vec![9, 15, 7, 20, 3]);
        assert!(is_same_tree(&t1(), &t1()));
        assert!(!is_same_tree(&t1(), &t2()));
        assert!(is_symmetric(&TreeNode::from_level_order(&[
            Some(1),
            Some(2),
            Some(2),
            Some(3),
            Some(4),
            Some(4),
            Some(3)
        ])));
        assert_eq!(level_order(&t1()), vec![vec![3], vec![9, 20], vec![15, 7]]);
        assert_eq!(
            zigzag_level_order(&t1()),
            vec![vec![3], vec![20, 9], vec![15, 7]]
        );
        assert_eq!(max_depth(&t1()), 3);
        assert_eq!(is_balanced(&t2()), true);
        assert!(has_path_sum(&t1(), 30));
        assert_eq!(path_sum(&t2(), 8), vec![vec![1, 3, 4]]);
        assert_eq!(right_side_view(&t1()), vec![3, 20, 7]);
        assert_eq!(inorder_traversal(&invert_tree(t1())), vec![7, 20, 15, 3, 9]);
        assert_eq!(kth_smallest(&bst(), 3), 4);
        assert_eq!(lowest_common_ancestor_bst(&bst(), 2, 8), 5);
        assert_eq!(lowest_common_ancestor(&bst(), 2, 4).unwrap().val, 3);
        assert_eq!(binary_tree_paths(&t2()), vec!["1->2", "1->3->4", "1->3->5"]);
        assert_eq!(path_sum_iii(&t2(), 8), 2);
        assert_eq!(diameter_of_binary_tree(&t1()), 3);
        assert!(is_subtree(
            &t1(),
            &TreeNode::from_level_order(&[Some(20), Some(15), Some(7)])
        ));
        assert_eq!(width_of_binary_tree(&t1()), 2);
    }

    #[test]
    fn builds_flattens_iterators() {
        let built = build_tree_pre_in(vec![3, 9, 20, 15, 7], vec![9, 3, 15, 20, 7]);
        assert_eq!(level_order(&built), level_order(&t1()));
        let built2 = build_tree_in_post(vec![9, 3, 15, 20, 7], vec![9, 15, 7, 20, 3]);
        assert_eq!(level_order(&built2), level_order(&t1()));
        let b = sorted_array_to_bst(&[-10, -3, 0, 5, 9]);
        assert_eq!(inorder_traversal(&b), vec![-10, -3, 0, 5, 9]);
        let flat = flatten(t1());
        assert_eq!(preorder_traversal(&flat), vec![3, 9, 20, 15, 7]);
        let mut it = BSTIterator::new(&bst());
        assert_eq!(it.next(), 2);
        assert_eq!(it.next(), 3);
        assert!(it.has_next());
        let n = NextNode {
            val: 1,
            left: None,
            right: None,
            next: None,
        };
        let r = Rc::new(RefCell::new(n));
        let out = connect_next(Some(r)).unwrap();
        assert_eq!(out.borrow().val, 1);
    }
}
