//! LeetCode 493. Reverse Pairs (Hard)
//!
//! Modified merge sort over `i64` values (avoiding overflow in `2 * nums[j]`).
//! Before merging two sorted halves, a two-pointer sweep counts pairs
//! `left[i] > 2 * right[j]` crossing the midpoint; recursive calls count
//! pairs entirely within each half.
//!
//! Time: O(n log n).  Space: O(n).

pub struct Solution;

impl Solution {
    pub fn reverse_pairs(nums: Vec<i32>) -> i32 {
        let mut values: Vec<i64> = nums.into_iter().map(i64::from).collect();
        Self::sort_and_count(&mut values) as i32
    }

    fn sort_and_count(values: &mut [i64]) -> i64 {
        let n = values.len();
        if n <= 1 {
            return 0;
        }

        let mid = n / 2;
        let mut count =
            Self::sort_and_count(&mut values[..mid]) + Self::sort_and_count(&mut values[mid..]);

        let (cross, merged) = {
            let (left, right) = values.split_at(mid);

            let mut cross = 0i64;
            let mut j = 0usize;
            for &x in left {
                while j < right.len() && x > 2 * right[j] {
                    j += 1;
                }
                cross += j as i64;
            }

            let mut merged = Vec::with_capacity(n);
            let mut i = 0usize;
            let mut j = 0usize;
            while i < left.len() && j < right.len() {
                if left[i] <= right[j] {
                    merged.push(left[i]);
                    i += 1;
                } else {
                    merged.push(right[j]);
                    j += 1;
                }
            }
            merged.extend_from_slice(&left[i..]);
            merged.extend_from_slice(&right[j..]);

            (cross, merged)
        };

        count += cross;
        values.copy_from_slice(&merged);
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::reverse_pairs(vec![1, 3, 2, 3, 1]), 2);
        assert_eq!(Solution::reverse_pairs(vec![2, 4, 3, 5, 1]), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::reverse_pairs(vec![]), 0);
        assert_eq!(Solution::reverse_pairs(vec![1]), 0);
        assert_eq!(Solution::reverse_pairs(vec![1, 2, 3, 4]), 0);
        assert_eq!(Solution::reverse_pairs(vec![4, 3, 2, 1]), 2);
        assert_eq!(Solution::reverse_pairs(vec![-5, -5]), 1);
        assert_eq!(
            Solution::reverse_pairs(vec![i32::MAX, i32::MIN]),
            1
        );
    }
}
