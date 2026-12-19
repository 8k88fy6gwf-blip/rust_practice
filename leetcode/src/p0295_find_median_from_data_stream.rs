//! LeetCode 295. Find Median from Data Stream (Hard)
//!
//! Two heaps: a max-heap for the lower half and a min-heap for the upper
//! half, kept balanced so their sizes differ by at most one.
//! addNum: O(log n), findMedian: O(1), Space: O(n).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct MedianFinder {
    low: BinaryHeap<i32>,           // max-heap: lower half
    high: BinaryHeap<Reverse<i32>>, // min-heap: upper half
}

impl Default for MedianFinder {
    fn default() -> Self {
        Self::new()
    }
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            low: BinaryHeap::new(),
            high: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        match self.low.peek() {
            Some(&top) if num <= top => self.low.push(num),
            _ => self.high.push(Reverse(num)),
        }
        if self.low.len() < self.high.len() {
            if let Some(Reverse(x)) = self.high.pop() {
                self.low.push(x);
            }
        } else if self.low.len() > self.high.len() + 1 {
            if let Some(x) = self.low.pop() {
                self.high.push(Reverse(x));
            }
        }
    }

    pub fn find_median(&mut self) -> f64 {
        if self.low.len() > self.high.len() {
            *self.low.peek().unwrap() as f64
        } else {
            let a = *self.low.peek().unwrap() as f64;
            let b = self.high.peek().unwrap().0 as f64;
            (a + b) / 2.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MedianFinder;

    #[test]
    fn example() {
        let mut mf = MedianFinder::new();
        mf.add_num(1);
        mf.add_num(2);
        assert!((mf.find_median() - 1.5).abs() < 1e-9);
        mf.add_num(3);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn descending_and_duplicates() {
        let mut mf = MedianFinder::new();
        for x in [6, 10, 2, 6, 5, 0, 6, 3, 1, 0] {
            mf.add_num(x);
        }
        assert!((mf.find_median() - 4.0).abs() < 1e-9);

        let mut mf = MedianFinder::new();
        mf.add_num(5);
        assert!((mf.find_median() - 5.0).abs() < 1e-9);
        mf.add_num(-5);
        assert!((mf.find_median() - 0.0).abs() < 1e-9);
        mf.add_num(-5);
        assert!((mf.find_median() + 5.0).abs() < 1e-9);
    }

    #[test]
    fn interleaved() {
        let mut mf = MedianFinder::new();
        mf.add_num(1);
        mf.add_num(1);
        assert!((mf.find_median() - 1.0).abs() < 1e-9);
        mf.add_num(3);
        mf.add_num(9);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
        mf.add_num(2);
        assert!((mf.find_median() - 2.0).abs() < 1e-9);
    }
}
