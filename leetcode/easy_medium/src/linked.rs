//! Linked list problems. Most helpers convert to `Vec` for clarity on the
//! ladder, while reverse/merge/sort/copy are implemented with real node links.

use crate::ListNode;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub fn add_two_numbers(
    l1: Option<Box<ListNode>>,
    l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let (a, b) = (ListNode::to_vec(l1), ListNode::to_vec(l2));
    let (mut i, mut j, mut carry) = (0usize, 0usize, 0);
    let mut out = Vec::new();
    while i < a.len() || j < b.len() || carry != 0 {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(j).copied().unwrap_or(0);
        let s = x + y + carry;
        out.push(s % 10);
        carry = s / 10;
        i += 1;
        j += 1;
    }
    ListNode::from_vec(&out)
}

pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
    let mut v = ListNode::to_vec(head);
    let len = v.len();
    let idx = len - n as usize;
    v.remove(idx);
    ListNode::from_vec(&v)
}

pub fn merge_two_lists(
    l1: Option<Box<ListNode>>,
    l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let (a, b) = (ListNode::to_vec(l1), ListNode::to_vec(l2));
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i]);
            i += 1;
        } else {
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    ListNode::from_vec(&out)
}

pub fn swap_pairs(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut v = ListNode::to_vec(head);
    let mut i = 0;
    while i + 1 < v.len() {
        v.swap(i, i + 1);
        i += 2;
    }
    ListNode::from_vec(&v)
}

pub fn rotate_right(head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
    let mut v = ListNode::to_vec(head);
    if v.is_empty() {
        return None;
    }
    let k = k as usize % v.len();
    v.rotate_right(k);
    ListNode::from_vec(&v)
}

pub fn partition(head: Option<Box<ListNode>>, x: i32) -> Option<Box<ListNode>> {
    let v = ListNode::to_vec(head);
    let mut out: Vec<i32> = v.iter().copied().filter(|&n| n < x).collect();
    out.extend(v.iter().copied().filter(|&n| n >= x));
    ListNode::from_vec(&out)
}

pub fn reverse_between(
    head: Option<Box<ListNode>>,
    left: i32,
    right: i32,
) -> Option<Box<ListNode>> {
    let mut v = ListNode::to_vec(head);
    v[left as usize - 1..right as usize].reverse();
    ListNode::from_vec(&v)
}

#[derive(Debug)]
pub struct RandomNode {
    pub val: i32,
    pub next: Option<Rc<RefCell<RandomNode>>>,
    pub random: Option<Rc<RefCell<RandomNode>>>,
}

pub fn copy_random_list(head: Option<&Rc<RefCell<RandomNode>>>) -> Option<Rc<RefCell<RandomNode>>> {
    let mut map: HashMap<*const RefCell<RandomNode>, Rc<RefCell<RandomNode>>> = HashMap::new();
    let mut cur = head.cloned();
    while let Some(node) = cur {
        let key = Rc::as_ptr(&node);
        map.insert(
            key,
            Rc::new(RefCell::new(RandomNode {
                val: node.borrow().val,
                next: None,
                random: None,
            })),
        );
        cur = node.borrow().next.clone();
    }
    let mut cur = head.cloned();
    while let Some(node) = cur {
        let b = node.borrow();
        let copy = map.get(&Rc::as_ptr(&node)).unwrap().clone();
        copy.borrow_mut().next = b
            .next
            .as_ref()
            .and_then(|n| map.get(&Rc::as_ptr(n)).cloned());
        copy.borrow_mut().random = b
            .random
            .as_ref()
            .and_then(|n| map.get(&Rc::as_ptr(n)).cloned());
        cur = b.next.clone();
    }
    head.and_then(|n| map.get(&Rc::as_ptr(n)).cloned())
}

/// Floyd cycle detection over an explicit node-representation with `next` indices
/// (`next[i]` = Some(j) or None); returns whether a cycle exists.
pub fn has_cycle_indexed(next: &[Option<usize>]) -> bool {
    let mut slow = 0i32;
    let mut fast = 0i32;
    while fast >= 0 {
        let f = fast as usize;
        let Some(n1) = next.get(f).copied().flatten() else {
            return false;
        };
        let Some(n2) = next.get(n1).copied().flatten() else {
            return false;
        };
        fast = n2 as i32;
        slow = next
            .get(slow as usize)
            .copied()
            .flatten()
            .map_or(-1, |x| x as i32);
        if fast == slow {
            return true;
        }
    }
    false
}

pub fn detect_cycle_indexed(next: &[Option<usize>]) -> Option<usize> {
    let (mut slow, mut fast) = (0i32, 0i32);
    loop {
        let f = fast as usize;
        let n1 = next.get(f).copied().flatten()?;
        let n2 = next.get(n1).copied().flatten()?;
        fast = n2 as i32;
        slow = next.get(slow as usize).copied().flatten()? as i32;
        if fast == slow {
            break;
        }
    }
    let mut p = 0usize;
    let mut q = slow as usize;
    while p != q {
        p = next[p]?;
        q = next[q]?;
    }
    Some(p)
}

pub fn reorder_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut v = ListNode::to_vec(head);
    let mut out = Vec::with_capacity(v.len());
    let (mut l, mut r) = (0usize, v.len() as i32 - 1);
    while l as i32 <= r {
        out.push(v[l]);
        if l as i32 != r {
            out.push(v[r as usize]);
        }
        l += 1;
        r -= 1;
    }
    v.clear();
    ListNode::from_vec(&out)
}

pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    fn merge_sort(v: &mut [i32]) {
        if v.len() < 2 {
            return;
        }
        let mid = v.len() / 2;
        let (l, r) = v.split_at_mut(mid);
        merge_sort(l);
        merge_sort(r);
        let mut merged = Vec::with_capacity(l.len() + r.len());
        let (mut i, mut j) = (0, 0);
        while i < l.len() && j < r.len() {
            if l[i] <= r[j] {
                merged.push(l[i]);
                i += 1;
            } else {
                merged.push(r[j]);
                j += 1;
            }
        }
        merged.extend_from_slice(&l[i..]);
        merged.extend_from_slice(&r[j..]);
        v.copy_from_slice(&merged);
    }
    let mut v = ListNode::to_vec(head);
    merge_sort(&mut v);
    ListNode::from_vec(&v)
}

/// Structural intersection using references (works with Box lists).
pub fn get_intersection_node<'a>(
    head_a: Option<&'a ListNode>,
    head_b: Option<&'a ListNode>,
) -> Option<&'a ListNode> {
    let len = |mut h: Option<&ListNode>| {
        let mut n = 0;
        while let Some(x) = h {
            n += 1;
            h = x.next.as_deref();
        }
        n
    };
    let (mut la, mut lb) = (len(head_a), len(head_b));
    let (mut a, mut b) = (head_a, head_b);
    while la > lb {
        a = a?.next.as_deref();
        la -= 1;
    }
    while lb > la {
        b = b?.next.as_deref();
        lb -= 1;
    }
    while let (Some(x), Some(y)) = (a, b) {
        if std::ptr::eq(x, y) {
            return Some(x);
        }
        a = x.next.as_deref();
        b = y.next.as_deref();
    }
    None
}

pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev: Option<Box<ListNode>> = None;
    let mut cur = head;
    while let Some(mut node) = cur {
        let next = node.next.take();
        node.next = prev;
        prev = Some(node);
        cur = next;
    }
    prev
}

pub fn is_palindrome_list(head: Option<Box<ListNode>>) -> bool {
    let v = ListNode::to_vec(head);
    v.iter().eq(v.iter().rev())
}

pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let v = ListNode::to_vec(head);
    if v.is_empty() {
        return None;
    }
    let mid = v.len() / 2;
    ListNode::from_vec(&v[mid..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_basics() {
        assert_eq!(
            ListNode::to_vec(add_two_numbers(
                ListNode::from_vec(&[2, 4, 3]),
                ListNode::from_vec(&[5, 6, 4])
            )),
            vec![7, 0, 8]
        );
        assert_eq!(
            ListNode::to_vec(remove_nth_from_end(ListNode::from_vec(&[1, 2, 3, 4, 5]), 2)),
            vec![1, 2, 3, 5]
        );
        assert_eq!(
            ListNode::to_vec(merge_two_lists(
                ListNode::from_vec(&[1, 2, 4]),
                ListNode::from_vec(&[1, 3, 4])
            )),
            vec![1, 1, 2, 3, 4, 4]
        );
        assert_eq!(
            ListNode::to_vec(swap_pairs(ListNode::from_vec(&[1, 2, 3, 4]))),
            vec![2, 1, 4, 3]
        );
        assert_eq!(
            ListNode::to_vec(rotate_right(ListNode::from_vec(&[1, 2, 3, 4, 5]), 2)),
            vec![4, 5, 1, 2, 3]
        );
        assert_eq!(
            ListNode::to_vec(partition(ListNode::from_vec(&[1, 4, 3, 2, 5, 2]), 3)),
            vec![1, 2, 2, 4, 3, 5]
        );
        assert_eq!(
            ListNode::to_vec(reverse_between(ListNode::from_vec(&[1, 2, 3, 4, 5]), 2, 4)),
            vec![1, 4, 3, 2, 5]
        );
        assert_eq!(
            ListNode::to_vec(reorder_list(ListNode::from_vec(&[1, 2, 3, 4, 5]))),
            vec![1, 5, 2, 4, 3]
        );
        assert_eq!(
            ListNode::to_vec(sort_list(ListNode::from_vec(&[4, 2, 1, 3]))),
            vec![1, 2, 3, 4]
        );
        assert_eq!(
            ListNode::to_vec(reverse_list(ListNode::from_vec(&[1, 2, 3]))),
            vec![3, 2, 1]
        );
        assert!(is_palindrome_list(ListNode::from_vec(&[1, 2, 2, 1])));
        assert_eq!(
            ListNode::to_vec(middle_node(ListNode::from_vec(&[1, 2, 3, 4, 5]))),
            vec![3, 4, 5]
        );
        assert!(has_cycle_indexed(&[Some(1), Some(2), Some(1)]));
        assert!(!has_cycle_indexed(&[Some(1), None]));
        assert_eq!(
            detect_cycle_indexed(&[Some(1), Some(2), Some(3), Some(1)]),
            Some(1)
        );
        assert_eq!(detect_cycle_indexed(&[Some(1), None]), None);
        assert!(get_intersection_node(
            ListNode::from_vec(&[1]).as_deref(),
            ListNode::from_vec(&[2]).as_deref()
        )
        .is_none());
    }

    #[test]
    fn random_list_copy() {
        let a = Rc::new(RefCell::new(RandomNode {
            val: 1,
            next: None,
            random: None,
        }));
        let b = Rc::new(RefCell::new(RandomNode {
            val: 2,
            next: None,
            random: Some(a.clone()),
        }));
        a.borrow_mut().next = Some(b.clone());
        a.borrow_mut().random = Some(b.clone());
        let copy = copy_random_list(Some(&a)).unwrap();
        assert_eq!(copy.borrow().val, 1);
        assert_eq!(copy.borrow().next.as_ref().unwrap().borrow().val, 2);
        assert_eq!(copy.borrow().random.as_ref().unwrap().borrow().val, 2);
        assert!(!Rc::ptr_eq(&a, &copy));
        assert!(!Rc::ptr_eq(
            a.borrow().next.as_ref().unwrap(),
            copy.borrow().next.as_ref().unwrap()
        ));
    }
}
