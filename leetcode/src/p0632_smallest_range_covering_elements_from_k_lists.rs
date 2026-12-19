//! LeetCode 632. Smallest Range Covering Elements from K Lists (Hard)
//!
//! K-way merge with a min-heap holding the current pointer of every list. The
//! range at each step is [heap min, running max]; advance the list owning the
//! minimum element. Tie-break equal widths by smaller left endpoint.
//! Time O(N log k) for N total elements and k lists, space O(k).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn smallest_range(nums: Vec<Vec<i32>>) -> Vec<i32> {
        let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();
        let mut cur_max = i32::MIN;

        for (list_idx, list) in nums.iter().enumerate() {
            if let Some(&v) = list.first() {
                heap.push(Reverse((v, list_idx, 0)));
                cur_max = cur_max.max(v);
            }
        }

        let mut best_start = i32::MIN;
        let mut best_end = i32::MAX;
        let mut best_width = i64::MAX;

        while let Some(Reverse((min_v, list_idx, elem_idx))) = heap.pop() {
            let width = cur_max as i64 - min_v as i64;
            if width < best_width || (width == best_width && min_v < best_start) {
                best_width = width;
                best_start = min_v;
                best_end = cur_max;
            }

            let next_idx = elem_idx + 1;
            if next_idx >= nums[list_idx].len() {
                // This list is exhausted; the range can only expand from here.
                break;
            }
            let next_v = nums[list_idx][next_idx];
            cur_max = cur_max.max(next_v);
            heap.push(Reverse((next_v, list_idx, next_idx)));
        }

        vec![best_start, best_end]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let nums = vec![
            vec![4, 10, 15, 24, 26],
            vec![0, 9, 12, 20],
            vec![5, 18, 22, 30],
        ];
        assert_eq!(Solution::smallest_range(nums), vec![20, 24]);

        let nums = vec![vec![1, 2, 3], vec![1, 2, 3], vec![1, 2, 3]];
        assert_eq!(Solution::smallest_range(nums), vec![1, 1]);
    }

    #[test]
    fn edge_cases() {
        // Single list: a zero-width range around the smallest element suffices.
        assert_eq!(Solution::smallest_range(vec![vec![1, 5, 9]]), vec![1, 1]);

        // Duplicate values across lists.
        assert_eq!(
            Solution::smallest_range(vec![vec![5], vec![5], vec![5]]),
            vec![5, 5]
        );

        // Negative values: [0, 3] (width 3) beats [-10, -5] and [-5, 0] (width 5).
        assert_eq!(
            Solution::smallest_range(vec![vec![-10, 0], vec![-5, 3]]),
            vec![0, 3]
        );
    }
}
