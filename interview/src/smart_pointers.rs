//! Smart pointers, interior mutability, and ownership-friendly data structures.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

/// Shared mutable tree using Rc<RefCell<T>> (single-threaded).
#[derive(Debug)]
pub struct RcNode {
    pub value: i32,
    pub children: Vec<Rc<RefCell<RcNode>>>,
}

impl RcNode {
    pub fn new(value: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(RcNode {
            value,
            children: Vec::new(),
        }))
    }

    pub fn push_child(parent: &Rc<RefCell<RcNode>>, child: Rc<RefCell<RcNode>>) {
        parent.borrow_mut().children.push(child);
    }

    pub fn sum(node: &Rc<RefCell<RcNode>>) -> i32 {
        let (value, children) = {
            let b = node.borrow();
            (b.value, b.children.clone())
        };
        value + children.iter().map(Self::sum).sum::<i32>()
    }
}

/// Arena-based linked list: avoids Rc<RefCell> overhead and borrow issues.
#[derive(Debug, Default)]
pub struct ArenaList {
    values: Vec<i32>,
    next: Vec<Option<usize>>,
    head: Option<usize>,
}

impl ArenaList {
    pub fn push_front(&mut self, v: i32) {
        let idx = self.values.len();
        self.values.push(v);
        self.next.push(self.head);
        self.head = Some(idx);
    }

    pub fn iter(&self) -> ArenaIter<'_> {
        ArenaIter {
            list: self,
            current: self.head,
        }
    }

    pub fn reverse_in_place(&mut self) {
        let mut prev: Option<usize> = None;
        let mut cur = self.head;
        while let Some(i) = cur {
            let nxt = self.next[i];
            self.next[i] = prev;
            prev = Some(i);
            cur = nxt;
        }
        self.head = prev;
    }
}

pub struct ArenaIter<'a> {
    list: &'a ArenaList,
    current: Option<usize>,
}

impl Iterator for ArenaIter<'_> {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        let i = self.current?;
        self.current = self.list.next[i];
        Some(self.list.values[i])
    }
}

/// `Cow`: borrow when possible, allocate only when transformation is needed.
pub fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    if !input.contains("  ") {
        Cow::Borrowed(input)
    } else {
        let mut out = String::with_capacity(input.len());
        let mut prev_space = false;
        for ch in input.chars() {
            if ch == ' ' {
                if !prev_space {
                    out.push(ch);
                }
                prev_space = true;
            } else {
                out.push(ch);
                prev_space = false;
            }
        }
        Cow::Owned(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_refcell_tree_sum() {
        let root = RcNode::new(1);
        let a = RcNode::new(2);
        let b = RcNode::new(3);
        let leaf = RcNode::new(4);
        RcNode::push_child(&a, leaf);
        RcNode::push_child(&root, a);
        RcNode::push_child(&root, b);
        assert_eq!(RcNode::sum(&root), 10);
        // Clone handles; RefCell allows mutation through shared handle.
        root.borrow_mut().value = 10;
        assert_eq!(RcNode::sum(&root), 19);
    }

    #[test]
    fn arena_list_push_and_reverse() {
        let mut list = ArenaList::default();
        for v in [1, 2, 3] {
            list.push_front(v);
        }
        assert_eq!(list.iter().collect::<Vec<_>>(), vec![3, 2, 1]);
        list.reverse_in_place();
        assert_eq!(list.iter().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn cow_borrows_when_clean() {
        let s = "hello world";
        let c = normalize_whitespace(s);
        assert!(matches!(c, Cow::Borrowed(_)));
        let messy = "a  b   c";
        let c2 = normalize_whitespace(messy);
        assert!(matches!(c2, Cow::Owned(_)));
        assert_eq!(c2, "a b c");
    }
}
