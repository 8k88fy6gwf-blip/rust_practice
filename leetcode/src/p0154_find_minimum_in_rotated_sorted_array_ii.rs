//! LeetCode 0154. Find Minimum in Rotated Sorted Array II (Hard)
//!
//! Binary search: if the middle element is larger than the right end, the
//! minimum lies to the right; if smaller, it lies at or left of the middle;
//! when equal, duplicates make the right end indistinguishable, so shrink it.
//! Time O(log n) on average and O(n) worst case, space O(1).

pub struct Solution;

impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0;
        }

        let mut left = 0usize;
        let mut right = nums.len() - 1;
        while left < right {
            let mid = left + (right - left) / 2;
            if nums[mid] > nums[right] {
                left = mid + 1;
            } else if nums[mid] < nums[right] {
                right = mid;
            } else {
                right -= 1;
            }
        }

        nums[left]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::find_min(vec![1, 3, 5]), 1);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::find_min(vec![2, 2, 2, 0, 1]), 0);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_min(vec![5]), 5);
        assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
        assert_eq!(Solution::find_min(vec![1, 1]), 1);
        assert_eq!(Solution::find_min(vec![2, 2, 2]), 2);
        assert_eq!(Solution::find_min(vec![1, 1, 0]), 0);
        assert_eq!(Solution::find_min(vec![1, 1, 1, 0, 1]), 0);
        assert_eq!(Solution::find_min(vec![10, 1, 10, 10, 10]), 1);
    }
}
