//! LeetCode 42. Trapping Rain Water (Hard)
//!
//! Two pointers with running left/right maxima: water above the lower side is
//! determined by that side's maximum. Time: O(n), Space: O(1).

pub struct Solution;

impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        if height.len() < 3 {
            return 0;
        }
        let (mut left, mut right) = (0usize, height.len() - 1);
        let (mut left_max, mut right_max) = (height[left], height[right]);
        let mut water = 0i64;

        while left < right {
            if left_max <= right_max {
                left += 1;
                left_max = left_max.max(height[left]);
                water += (left_max - height[left]) as i64;
            } else {
                right -= 1;
                right_max = right_max.max(height[right]);
                water += (right_max - height[right]) as i64;
            }
        }

        water as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]),
            6
        );
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::trap(vec![]), 0);
        assert_eq!(Solution::trap(vec![5]), 0);
        assert_eq!(Solution::trap(vec![1, 2]), 0);
        assert_eq!(Solution::trap(vec![1, 2, 3, 4]), 0);
        assert_eq!(Solution::trap(vec![4, 3, 2, 1]), 0);
        assert_eq!(Solution::trap(vec![3, 0, 0, 0, 3]), 9);
    }
}
