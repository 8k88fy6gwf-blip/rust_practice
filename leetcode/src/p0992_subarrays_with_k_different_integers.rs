//! LeetCode 992. Subarrays with K Different Integers (Hard)
//!
//! Exactly k distinct equals atMost(k) minus atMost(k - 1). Each atMost count
//! is computed with a sliding window and a frequency map.
//! Time O(n), space O(n).

use std::collections::HashMap;

pub struct Solution;

fn at_most(nums: &[i32], k: i32) -> i64 {
    if k < 0 {
        return 0;
    }
    let limit = k as usize;
    let mut counts: HashMap<i32, usize> = HashMap::new();
    let mut distinct = 0usize;
    let mut left = 0usize;
    let mut total = 0i64;

    for right in 0..nums.len() {
        let entry = counts.entry(nums[right]).or_insert(0);
        if *entry == 0 {
            distinct += 1;
        }
        *entry += 1;

        while distinct > limit {
            let left_entry = counts.get_mut(&nums[left]).expect("window value present");
            *left_entry -= 1;
            if *left_entry == 0 {
                distinct -= 1;
            }
            left += 1;
        }
        total += (right + 1 - left) as i64;
    }
    total
}

impl Solution {
    pub fn subarrays_with_k_distinct(nums: Vec<i32>, k: i32) -> i32 {
        (at_most(&nums, k) - at_most(&nums, k - 1)) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::subarrays_with_k_distinct(vec![1, 2, 1, 2, 3], 2),
            7
        );
        assert_eq!(
            Solution::subarrays_with_k_distinct(vec![1, 2, 1, 3, 4], 3),
            3
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 1, 1], 1), 6);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 1, 1], 2), 0);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 3], 0), 0);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 3], 5), 0);
    }
}
