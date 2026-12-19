//! LeetCode 4. Median of Two Sorted Arrays (Hard)
//!
//! Binary search for the partition of the shorter array: find `i` such that
//! `a[i-1] <= b[j]` and `b[j-1] <= a[i]`, where `i + j = (m + n + 1) / 2`.
//! Time: O(log(min(m, n))), Space: O(1).

pub struct Solution;

impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        let (a, b) = if nums1.len() <= nums2.len() {
            (&nums1, &nums2)
        } else {
            (&nums2, &nums1)
        };
        let (m, n) = (a.len(), b.len());
        if m + n == 0 {
            return 0.0;
        }
        let half = (m + n + 1) / 2;
        let (mut lo, mut hi) = (0usize, m);

        loop {
            let i = (lo + hi) / 2;
            let j = half - i;

            let max_left_a = if i == 0 { i32::MIN } else { a[i - 1] };
            let min_right_a = if i == m { i32::MAX } else { a[i] };
            let max_left_b = if j == 0 { i32::MIN } else { b[j - 1] };
            let min_right_b = if j == n { i32::MAX } else { b[j] };

            if max_left_a <= min_right_b && max_left_b <= min_right_a {
                let left = max_left_a.max(max_left_b) as f64;
                return if (m + n) % 2 == 1 {
                    left
                } else {
                    let right = min_right_a.min(min_right_b) as f64;
                    (left + right) / 2.0
                };
            } else if max_left_a > min_right_b {
                hi = i - 1;
            } else {
                lo = i + 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![1, 3], vec![2]),
            2.0
        );
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![1, 2], vec![3, 4]),
            2.5
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_median_sorted_arrays(vec![], vec![1]), 1.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![2], vec![]), 2.0);
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![0, 0], vec![0, 0]),
            0.0
        );
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![1, 2, 3], vec![]),
            2.0
        );
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![1, 2, 3, 4], vec![]),
            2.5
        );
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![-5, -3], vec![-4, -2]),
            -3.5
        );
    }
}
