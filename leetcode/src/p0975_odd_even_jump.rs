//! LeetCode 975. Odd Even Jump (Hard)
//!
//! Process indices from right to left. For an odd jump, the destination is the
//! nearest index (smallest index) among values >= arr[i] with the smallest
//! such value; an even jump analogously picks the largest value <= arr[i].
//! A BTreeMap value -> nearest index to the right finds that unique target,
//! and odd[i] / even[i] record whether the end is reachable from i.
//! Time O(n log n), space O(n).

use std::collections::BTreeMap;

pub struct Solution;

impl Solution {
    pub fn odd_even_jumps(arr: Vec<i32>) -> i32 {
        let n = arr.len();
        if n == 0 {
            return 0;
        }

        let mut odd = vec![false; n];
        let mut even = vec![false; n];
        odd[n - 1] = true;
        even[n - 1] = true;

        // Value -> smallest index strictly to the right encountered so far.
        let mut nearest: BTreeMap<i32, usize> = BTreeMap::new();
        nearest.insert(arr[n - 1], n - 1);

        for i in (0..n - 1).rev() {
            let value = arr[i];

            // Odd jump: smallest value >= arr[i], breaking ties by smallest index.
            if let Some((_, &target)) = nearest.range(value..).next() {
                odd[i] = even[target];
            }

            // Even jump: largest value <= arr[i], breaking ties by smallest index.
            if let Some((_, &target)) = nearest.range(..=value).next_back() {
                even[i] = odd[target];
            }

            // Current index is the smallest index for this value to future queries.
            nearest.insert(value, i);
        }

        odd.iter().filter(|&&good| good).count() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::odd_even_jumps(vec![10, 13, 12, 14, 15]), 2);
        assert_eq!(Solution::odd_even_jumps(vec![2, 3, 1, 1, 4]), 3);
        assert_eq!(Solution::odd_even_jumps(vec![5, 1, 3, 4, 2]), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::odd_even_jumps(vec![1]), 1);
        // Increasing: odd jumps climb one value at a time, then the even jump
        // has no larger-or-equal target and only the last two indices succeed.
        assert_eq!(Solution::odd_even_jumps(vec![1, 2, 3, 4, 5]), 2);
        assert_eq!(Solution::odd_even_jumps(vec![5, 4, 3, 2, 1]), 1);
        // Equal values always jump to the nearest index, so all three succeed.
        assert_eq!(Solution::odd_even_jumps(vec![7, 7, 7]), 3);
    }
}
