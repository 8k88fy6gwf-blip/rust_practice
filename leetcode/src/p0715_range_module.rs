//! LeetCode 0715. Range Module (Hard)
//!
//! Store disjoint, non-adjacent half-open intervals in a `BTreeMap` keyed by
//! their start. Adding merges overlapping/touching intervals, removing splits
//! them, and querying checks whether a single stored interval covers the query.
//! Time O(log n + k) per operation for k touched intervals, space O(n).

use std::collections::BTreeMap;

pub struct RangeModule {
    intervals: BTreeMap<i32, i32>,
}

impl RangeModule {
    pub fn new() -> Self {
        Self {
            intervals: BTreeMap::new(),
        }
    }

    pub fn add_range(&mut self, left: i32, right: i32) {
        if left >= right {
            return;
        }
        let mut start = left;
        let mut end = right;

        if let Some((&s, &e)) = self.intervals.range(..=left).next_back() {
            if e >= left {
                start = s;
                end = end.max(e);
                self.intervals.remove(&s);
            }
        }

        loop {
            let next = self
                .intervals
                .range(start..=end)
                .next()
                .map(|(&s, &e)| (s, e));
            match next {
                Some((s, e)) => {
                    self.intervals.remove(&s);
                    end = end.max(e);
                }
                None => break,
            }
        }

        self.intervals.insert(start, end);
    }

    pub fn query_range(&self, left: i32, right: i32) -> bool {
        if left >= right {
            return true;
        }
        self.intervals
            .range(..=left)
            .next_back()
            .map_or(false, |(_, &e)| e >= right)
    }

    pub fn remove_range(&mut self, left: i32, right: i32) {
        if left >= right {
            return;
        }
        let overlaps: Vec<(i32, i32)> = self
            .intervals
            .range(..right)
            .filter(|(_, &e)| e > left)
            .map(|(&s, &e)| (s, e))
            .collect();
        for (s, e) in overlaps {
            self.intervals.remove(&s);
            if s < left {
                self.intervals.insert(s, left);
            }
            if e > right {
                self.intervals.insert(right, e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let mut range_module = RangeModule::new();
        range_module.add_range(10, 20);
        range_module.remove_range(14, 16);
        assert!(range_module.query_range(10, 14));
        assert!(!range_module.query_range(13, 15));
        assert!(range_module.query_range(16, 17));
    }

    #[test]
    fn merging_and_splitting() {
        let mut rm = RangeModule::new();
        rm.add_range(0, 5);
        rm.add_range(3, 8);
        assert!(rm.query_range(0, 8));

        rm.add_range(10, 12);
        rm.add_range(8, 10);
        assert!(rm.query_range(0, 12));

        rm.remove_range(4, 6);
        assert!(rm.query_range(0, 4));
        assert!(!rm.query_range(4, 6));
        assert!(rm.query_range(6, 12));
        assert!(!rm.query_range(0, 12));

        rm.remove_range(0, 100);
        assert!(!rm.query_range(0, 12));
    }

    #[test]
    fn touching_and_edge_cases() {
        let mut rm = RangeModule::new();
        assert!(!rm.query_range(0, 1));
        assert!(rm.query_range(5, 5));

        rm.add_range(10, 20);
        rm.remove_range(14, 16);
        rm.add_range(14, 15);
        assert!(rm.query_range(10, 15));
        assert!(!rm.query_range(15, 16));

        rm.add_range(15, 16);
        assert!(rm.query_range(10, 20));

        rm.add_range(30, 30);
        assert!(!rm.query_range(30, 31));
        rm.remove_range(20, 20);
        assert!(rm.query_range(10, 20));
    }
}
