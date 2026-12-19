//! LeetCode 25. Reverse Nodes in k-Group (Hard)
//!
//! Walk the list in blocks of k: if a full block remains, detach and reverse
//! it in place with Box re-linking, then append it to the result tail.
//! Time: O(n), Space: O(1) beyond the nodes themselves.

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
    pub fn reverse_k_group(mut head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
        if k <= 1 || head.is_none() {
            return head;
        }
        let k = k as usize;

        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;

        loop {
            // Check that at least k nodes remain.
            let mut count = 0;
            let mut cur = head.as_deref();
            while count < k {
                match cur {
                    Some(node) => {
                        cur = node.next.as_deref();
                        count += 1;
                    }
                    None => break,
                }
            }
            if count < k {
                tail.next = head;
                break;
            }

            // Detach the next k nodes and reverse them.
            let mut reversed: Option<Box<ListNode>> = None;
            let mut rest = head;
            for _ in 0..k {
                let mut node = rest.take().unwrap();
                rest = node.next.take();
                node.next = reversed;
                reversed = Some(node);
            }

            tail.next = reversed;
            for _ in 0..k {
                tail = tail.next.as_deref_mut().unwrap();
            }
            head = rest;
            if head.is_none() {
                break;
            }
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
    fn examples() {
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1, 2, 3, 4, 5]), 2)),
            vec![2, 1, 4, 3, 5]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1, 2, 3, 4, 5]), 3)),
            vec![3, 2, 1, 4, 5]
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            to_vec(Solution::reverse_k_group(None, 3)),
            Vec::<i32>::new()
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1]), 1)),
            vec![1]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1, 2, 3]), 1)),
            vec![1, 2, 3]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1, 2]), 5)),
            vec![1, 2]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(&[1, 2, 3, 4, 5, 6]), 3)),
            vec![3, 2, 1, 6, 5, 4]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(
                from_vec(&[1, 2, 3, 4, 5, 6, 7]),
                3
            )),
            vec![3, 2, 1, 6, 5, 4, 7]
        );
    }
}
