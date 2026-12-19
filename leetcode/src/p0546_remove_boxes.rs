//! LeetCode 546. Remove Boxes (Hard)
//!
//! Interval DP with an extra parameter: `dp(l, r, k)` is the best score for
//! `boxes[l..=r]` when `k` boxes equal to `boxes[r]` are already attached to
//! its right.  We either remove `boxes[r]` together with those `k` boxes, or
//! merge it with an earlier equal-colored box after clearing the boxes in
//! between.
//!
//! Time: O(n^4) worst case.  Space: O(n^3).

pub struct Solution;

impl Solution {
    pub fn remove_boxes(boxes: Vec<i32>) -> i32 {
        let n = boxes.len();
        if n == 0 {
            return 0;
        }
        let mut memo = vec![vec![vec![-1i32; n + 1]; n]; n];
        Self::dp(&boxes, &mut memo, 0, n as i32 - 1, 0)
    }

    fn dp(boxes: &[i32], memo: &mut [Vec<Vec<i32>>], l: usize, r: i32, k: usize) -> i32 {
        if r < l as i32 {
            return 0;
        }
        let mut r = r as usize;
        let mut k = k;

        // Consecutive boxes of the same color can always be removed together.
        while r > l && boxes[r] == boxes[r - 1] {
            r -= 1;
            k += 1;
        }

        if memo[l][r][k] != -1 {
            return memo[l][r][k];
        }

        let group = k as i32 + 1;
        let mut best = Self::dp(boxes, memo, l, r as i32 - 1, 0) + group * group;

        for i in l..r {
            if boxes[i] == boxes[r] {
                let with_left = Self::dp(boxes, memo, l, i as i32, k + 1);
                let middle = Self::dp(boxes, memo, i + 1, r as i32 - 1, 0);
                best = best.max(with_left + middle);
            }
        }

        memo[l][r][k] = best;
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::remove_boxes(vec![1, 3, 2, 2, 2, 3, 4, 3, 1]),
            23
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::remove_boxes(vec![]), 0);
        assert_eq!(Solution::remove_boxes(vec![1]), 1);
        assert_eq!(Solution::remove_boxes(vec![1, 1]), 4);
        assert_eq!(Solution::remove_boxes(vec![1, 1, 1]), 9);
        assert_eq!(Solution::remove_boxes(vec![1, 2]), 2);
        assert_eq!(Solution::remove_boxes(vec![1, 2, 1]), 5);
    }
}
