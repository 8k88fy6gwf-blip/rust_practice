//! LeetCode 23. Merge k Sorted Lists (Hard)
//!
//! Min-heap over the heads of all lists: repeatedly pop the smallest node and
//! push its successor. Time: O(N log k), Space: O(k), where N is total nodes.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let mut lists = lists;
        let mut heap: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();

        for (idx, list) in lists.iter().enumerate() {
            if let Some(node) = list {
                heap.push(Reverse((node.val, idx)));
            }
        }

        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;

        while let Some(Reverse((_, idx))) = heap.pop() {
            let mut node = lists[idx].take().unwrap();
            let next = node.next.take();
            if let Some(ref next_node) = next {
                heap.push(Reverse((next_node.val, idx)));
            }
            lists[idx] = next;
            tail.next = Some(node);
            tail = tail.next.as_deref_mut().unwrap();
        }

        dummy.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_vec(v: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &x in v.iter().rev() {
            head = Some(Box::new(ListNode { val: x, next: head }));
        }
        head
    }

    fn to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = node.next;
        }
        out
    }

    #[test]
    fn example() {
        let lists = vec![
            from_vec(&[1, 4, 5]),
            from_vec(&[1, 3, 4]),
            from_vec(&[2, 6]),
        ];
        assert_eq!(
            to_vec(Solution::merge_k_lists(lists)),
            vec![1, 1, 2, 3, 4, 4, 5, 6]
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(to_vec(Solution::merge_k_lists(vec![])), Vec::<i32>::new());
        assert_eq!(
            to_vec(Solution::merge_k_lists(vec![None, None])),
            Vec::<i32>::new()
        );
        assert_eq!(
            to_vec(Solution::merge_k_lists(vec![from_vec(&[-2, 0, 7])])),
            vec![-2, 0, 7]
        );
        let lists = vec![
            None,
            from_vec(&[5]),
            from_vec(&[-1, 3]),
            None,
            from_vec(&[3, 9]),
        ];
        assert_eq!(
            to_vec(Solution::merge_k_lists(lists)),
            vec![-1, 3, 3, 5, 9]
        );
    }
}
