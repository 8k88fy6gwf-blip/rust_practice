//! LeetCode 410. Split Array Largest Sum (Hard)
//!
//! Binary search the smallest feasible maximum subarray sum.  For a fixed
//! limit, greedily packing each part as full as possible gives the minimum
//! number of parts needed.
//!
//! Time: O(n * log(sum(nums))).  Space: O(1).

pub struct Solution;

impl Solution {
    pub fn split_array(nums: Vec<i32>, m: i32) -> i32 {
        let mut lo = nums.iter().copied().max().unwrap_or(0) as i64;
        let mut hi: i64 = nums.iter().map(|&x| x as i64).sum();

        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if Self::feasible(&nums, mid, m) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        lo as i32
    }

    fn feasible(nums: &[i32], limit: i64, m: i32) -> bool {
        let mut parts = 1;
        let mut current = 0i64;

        for &num in nums {
            let x = num as i64;
            if current + x > limit {
                parts += 1;
                if parts > m {
                    return false;
                }
                current = x;
            } else {
                current += x;
            }
        }

        parts <= m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::split_array(vec![7, 2, 5, 10, 8], 2), 18);
        assert_eq!(Solution::split_array(vec![1, 2, 3, 4, 5], 2), 9);
        assert_eq!(Solution::split_array(vec![1, 4, 4], 3), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::split_array(vec![1], 1), 1);
        assert_eq!(Solution::split_array(vec![1, 2], 1), 3);
        assert_eq!(Solution::split_array(vec![0, 0, 0], 2), 0);
        assert_eq!(Solution::split_array(vec![5, 1, 1, 1, 1], 3), 5);
        assert_eq!(Solution::split_array(vec![1, 1, 1, 1, 1], 5), 1);
    }
}
