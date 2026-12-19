//! LeetCode 352. Data Stream as Disjoint Intervals (Hard)
//!
//! Store disjoint intervals keyed by start in a `BTreeMap<start, end>`.
//! Inserting a value checks whether it is already covered, then merges with an
//! adjacent predecessor and/or successor using logarithmic lookups.
//! Time O(log n) per `add_num`, O(n) per `get_intervals`; space O(n).

use std::collections::BTreeMap;
use std::ops::Bound;

pub struct SummaryRanges {
    intervals: BTreeMap<i32, i32>,
}

impl SummaryRanges {
    pub fn new() -> Self {
        Self {
            intervals: BTreeMap::new(),
        }
    }

    pub fn add_num(&mut self, value: i32) {
        // Already covered by an existing interval?
        if let Some((_, &end)) = self.intervals.range(..=value).next_back() {
            if end >= value {
                return;
            }
        }

        let mut start = value;
        let mut end = value;

        // Merge with a predecessor ending at value - 1.
        if let Some((&prev_start, &prev_end)) = self.intervals.range(..value).next_back() {
            if prev_end as i64 + 1 == value as i64 {
                start = prev_start;
                self.intervals.remove(&prev_start);
            }
        }

        // Merge with a successor starting at value + 1.
        if let Some((&next_start, &next_end)) = self
            .intervals
            .range((Bound::Excluded(value), Bound::Unbounded))
            .next()
        {
            if next_start as i64 == value as i64 + 1 {
                end = next_end;
                self.intervals.remove(&next_start);
            }
        }

        self.intervals.insert(start, end);
    }

    pub fn get_intervals(&mut self) -> Vec<Vec<i32>> {
        self.intervals
            .iter()
            .map(|(&start, &end)| vec![start, end])
            .collect()
    }
}

impl Default for SummaryRanges {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_example() {
        let mut sr = SummaryRanges::new();
        sr.add_num(1);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1]]);
        sr.add_num(3);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1], vec![3, 3]]);
        sr.add_num(7);
        assert_eq!(sr.get_intervals(), vec![vec![1, 1], vec![3, 3], vec![7, 7]]);
        sr.add_num(2);
        assert_eq!(sr.get_intervals(), vec![vec![1, 3], vec![7, 7]]);
        sr.add_num(6);
        assert_eq!(sr.get_intervals(), vec![vec![1, 3], vec![6, 7]]);
    }

    #[test]
    fn merges_both_sides_and_ignores_duplicates() {
        let mut sr = SummaryRanges::new();
        sr.add_num(5);
        sr.add_num(3);
        sr.add_num(4);
        assert_eq!(sr.get_intervals(), vec![vec![3, 5]]);
        sr.add_num(4);
        sr.add_num(3);
        sr.add_num(5);
        assert_eq!(sr.get_intervals(), vec![vec![3, 5]]);
    }

    #[test]
    fn extreme_values() {
        let mut sr = SummaryRanges::new();
        sr.add_num(i32::MAX);
        sr.add_num(i32::MAX - 1);
        sr.add_num(i32::MIN);
        sr.add_num(i32::MIN + 1);
        assert_eq!(
            sr.get_intervals(),
            vec![vec![i32::MIN, i32::MIN + 1], vec![i32::MAX - 1, i32::MAX]]
        );
    }

    #[test]
    fn empty_intervals() {
        let mut sr = SummaryRanges::new();
        assert_eq!(sr.get_intervals(), Vec::<Vec<i32>>::new());
    }
}
