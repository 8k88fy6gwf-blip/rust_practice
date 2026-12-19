//! LeetCode 0732. My Calendar III (Hard)
//!
//! Maintain a dynamic segment tree over times `[0, 1e9]` storing maximum
//! coverage in each node. Booking `[start, end)` is an inclusive range add on
//! `[start, end - 1]`, and the root's maximum answers the query.
//! Time O(log C) per booking with C = 1e9, space O(q log C) for q bookings.

pub struct MyCalendarThree {
    root: Node,
}

struct Node {
    max: i32,
    lazy: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Node {
    fn new() -> Self {
        Self {
            max: 0,
            lazy: 0,
            left: None,
            right: None,
        }
    }

    fn update(&mut self, left: i64, right: i64, ql: i64, qr: i64) {
        if ql <= left && right <= qr {
            self.lazy += 1;
            self.max += 1;
            return;
        }
        let mid = left + (right - left) / 2;
        if ql <= mid {
            self.left
                .get_or_insert_with(|| Box::new(Node::new()))
                .update(left, mid, ql, qr);
        }
        if qr > mid {
            self.right
                .get_or_insert_with(|| Box::new(Node::new()))
                .update(mid + 1, right, ql, qr);
        }
        let left_max = self.left.as_ref().map_or(0, |node| node.max);
        let right_max = self.right.as_ref().map_or(0, |node| node.max);
        self.max = self.lazy + left_max.max(right_max);
    }
}

impl MyCalendarThree {
    pub fn new() -> Self {
        Self { root: Node::new() }
    }

    pub fn book(&mut self, start: i32, end: i32) -> i32 {
        const MAX_TIME: i64 = 1_000_000_000;
        if end > start {
            let ql = start as i64;
            let qr = end as i64 - 1;
            if ql <= MAX_TIME && qr >= 0 {
                self.root
                    .update(0, MAX_TIME, ql.max(0), qr.min(MAX_TIME));
            }
        }
        self.root.max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(10, 20), 1);
        assert_eq!(cal.book(50, 60), 1);
        assert_eq!(cal.book(10, 40), 2);
        assert_eq!(cal.book(5, 15), 3);
        assert_eq!(cal.book(5, 10), 3);
        assert_eq!(cal.book(25, 55), 3);
    }

    #[test]
    fn repeated_and_disjoint_events() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(0, 10), 1);
        assert_eq!(cal.book(10, 20), 1);
        assert_eq!(cal.book(0, 10), 2);
        assert_eq!(cal.book(0, 10), 3);
        assert_eq!(cal.book(5, 10), 4);
        assert_eq!(cal.book(5, 15), 5);
    }

    #[test]
    fn boundary_cases() {
        let mut cal = MyCalendarThree::new();
        assert_eq!(cal.book(0, 1), 1);
        assert_eq!(cal.book(1, 2), 1);
        assert_eq!(cal.book(0, 1_000_000_000), 2);
        assert_eq!(cal.book(0, 1_000_000_000), 3);
        assert_eq!(cal.book(999_999_999, 1_000_000_000), 3);
    }
}
