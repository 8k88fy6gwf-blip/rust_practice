//! LeetCode 0164. Maximum Gap (Hard)
//!
//! Pigeonhole bucket sort: with `n` values over a range, the maximum gap is at
//! least `ceil(range / (n - 1))`, so keeping only the min and max of each
//! bucket of that width and scanning adjacent non-empty buckets finds the
//! answer without fully sorting.
//! Time O(n), space O(n).

pub struct Solution;

impl Solution {
    pub fn maximum_gap(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n < 2 {
            return 0;
        }

        let min = *nums.iter().min().unwrap() as i64;
        let max = *nums.iter().max().unwrap() as i64;
        if min == max {
            return 0;
        }

        let range = max - min;
        let count_minus_one = n as i64 - 1;
        let bucket_size = (range + count_minus_one - 1) / count_minus_one;
        let bucket_count = (range / bucket_size + 1) as usize;

        let mut buckets: Vec<Option<(i64, i64)>> = vec![None; bucket_count];
        for &value in &nums {
            let value = value as i64;
            let idx = ((value - min) / bucket_size) as usize;
            match &mut buckets[idx] {
                Some((lo, hi)) => {
                    if value < *lo {
                        *lo = value;
                    }
                    if value > *hi {
                        *hi = value;
                    }
                }
                None => buckets[idx] = Some((value, value)),
            }
        }

        let mut max_gap = 0i64;
        let mut previous_high: Option<i64> = None;
        for bucket in &buckets {
            if let Some((low, high)) = *bucket {
                if let Some(previous) = previous_high {
                    max_gap = max_gap.max(low - previous);
                }
                previous_high = Some(high);
            }
        }

        max_gap as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::maximum_gap(vec![3, 6, 9, 1]), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::maximum_gap(vec![10]), 0);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::maximum_gap(Vec::new()), 0);
        assert_eq!(Solution::maximum_gap(vec![1, 1, 1, 1]), 0);
        assert_eq!(Solution::maximum_gap(vec![1, 3, 6, 10]), 4);
        assert_eq!(Solution::maximum_gap(vec![5, 4, 3, 2, 1]), 1);
        assert_eq!(Solution::maximum_gap(vec![1, 100]), 99);
        assert_eq!(Solution::maximum_gap(vec![0, 1_000_000_000]), 1_000_000_000);
    }
}
