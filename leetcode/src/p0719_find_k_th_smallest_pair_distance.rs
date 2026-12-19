//! LeetCode 0719. Find K-th Smallest Pair Distance (Hard)
//!
//! Sort the numbers, then binary search the answer. For a candidate distance d,
//! a two-pointer scan counts pairs with difference <= d in O(n); the smallest d
//! with at least k such pairs is the k-th smallest distance.
//! Time O(n log n + n log(max - min)), space O(n).

pub struct Solution;

impl Solution {
    pub fn smallest_distance_pair(nums: Vec<i32>, k: i32) -> i32 {
        let mut nums = nums;
        nums.sort_unstable();
        let n = nums.len();
        if n < 2 || k <= 0 {
            return 0;
        }
        let k = k as usize;

        let mut lo = 0i64;
        let mut hi = nums[n - 1] as i64 - nums[0] as i64;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let mut count = 0usize;
            let mut left = 0usize;
            for right in 0..n {
                while nums[right] as i64 - nums[left] as i64 > mid {
                    left += 1;
                }
                count += right - left;
                if count >= k {
                    break;
                }
            }
            if count >= k {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::smallest_distance_pair(vec![1, 3, 1], 1), 0);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::smallest_distance_pair(vec![1, 1, 0], 2), 1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::smallest_distance_pair(vec![0, 10], 1), 10);
        assert_eq!(Solution::smallest_distance_pair(vec![5, 5, 5, 5], 6), 0);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 1), 0);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 2), 5);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 3), 5);
    }
}
