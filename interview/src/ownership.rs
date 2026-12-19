//! Ownership, borrowing, lifetimes, and Copy/Clone.

use std::fmt::Display;

/// Longest of two string slices; the returned reference lives as long as
/// both inputs (lifetime `'a` ties all three together).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Safe disjoint mutable slices without `unsafe`.
pub fn split_pair<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    assert!(mid <= slice.len());
    slice.split_at_mut(mid)
}

/// Generic function: monomorphized per concrete type.
pub fn describe_max<T: Ord + Display + Copy>(a: T, b: T) -> String {
    let m = if a >= b { a } else { b };
    format!("max={m}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug)]
pub struct NamedBuffer {
    pub name: String,
    pub data: Vec<u8>,
}

impl NamedBuffer {
    /// Takes ownership; caller can no longer use its `String`/`Vec`.
    pub fn new(name: String, data: Vec<u8>) -> Self {
        Self { name, data }
    }

    /// Borrows data immutably.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Mutable borrow; exclusive access enforced at compile time.
    pub fn push_byte(&mut self, b: u8) {
        self.data.push(b);
    }

    /// Consuming method: returns the owned parts.
    pub fn into_parts(self) -> (String, Vec<u8>) {
        (self.name, self.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifetimes_pick_longer() {
        let s1 = String::from("alpha");
        let s2 = "beta gamma";
        assert_eq!(longest(&s1, s2), "beta gamma");
        // For unique static strings the returned reference can outlive both locals.
        assert_eq!(longest("aa", "bbbb"), "bbbb");
    }

    #[test]
    fn split_pair_allows_independent_mutable_borrows() {
        let mut v = vec![1, 2, 3, 4, 5];
        let (left, right) = split_pair(&mut v, 2);
        left[0] = 10;
        right[0] = 30;
        assert_eq!(v, vec![10, 2, 30, 4, 5]);
    }

    #[test]
    fn generic_describe_max() {
        assert_eq!(describe_max(3, 9), "max=9");
        assert_eq!(describe_max('z', 'a'), "max=z");
        assert_eq!(describe_max("abc", "zz"), "max=zz");
    }

    #[test]
    fn copy_vs_move() {
        let p = Point { x: 1, y: 2 };
        let q = p; // Copy: p remains usable
        assert_eq!(p, q);

        let buf = NamedBuffer::new(String::from("demo"), vec![1, 2]);
        let len = buf.len(); // borrow
        assert_eq!(len, 2);
        let (name, data) = buf.into_parts(); // move: buf consumed here
        assert_eq!(name, "demo");
        assert_eq!(data, vec![1, 2]);
    }

    #[test]
    fn mutable_borrow_changes_state() {
        let mut b = NamedBuffer::new("x".into(), vec![]);
        assert!(b.is_empty());
        b.push_byte(7);
        assert_eq!(b.data, vec![7]);
    }
}
