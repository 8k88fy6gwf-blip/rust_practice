//! LeetCode 689. Maximum Sum of 3 Non-Overlapping Subarrays (Hard)
//!
//! Precompute every length-k window sum, plus `best_left[j]` (leftmost best
//! window starting at or before j) and `best_right[j]` (leftmost best window
//! starting at or after j). For each middle window, combine the best left and
//! best right windows. Scanning middle starts left-to-right with strict updates
//! yields the lexicographically smallest index triplet on ties.
//! Time O(n), space O(n).

pub struct Solution;

impl Solution {
    pub fn max_sum_of_three_subarrays(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let n = nums.len();
        if n < 3 * k {
            return Vec::new();
        }

        let mut prefix = vec![0i64; n + 1];
        for i in 0..n {
            prefix[i + 1] = prefix[i] + nums[i] as i64;
        }

        let m = n - k + 1; // number of length-k windows
        let w: Vec<i64> = (0..m).map(|i| prefix[i + k] - prefix[i]).collect();

        // best_left[j]: start index of max-sum window in [0, j], smallest index on ties.
        let mut best_left = vec![0usize; m];
        for j in 1..m {
            best_left[j] = if w[j] > w[best_left[j - 1]] {
                j
            } else {
                best_left[j - 1]
            };
        }

        // best_right[j]: start index of max-sum window in [j, m-1], smallest index on ties.
        let mut best_right = vec![0usize; m];
        best_right[m - 1] = m - 1;
        for j in (0..m - 1).rev() {
            best_right[j] = if w[j] >= w[best_right[j + 1]] {
                j
            } else {
                best_right[j + 1]
            };
        }

        let mut best_total = i64::MIN;
        let mut ans = vec![0i32; 3];
        for mid in k..=n - 2 * k {
            let left = best_left[mid - k];
            let right = best_right[mid + k];
            let total = w[left] + w[mid] + w[right];
            if total > best_total {
                best_total = total;
                ans = vec![left as i32, mid as i32, right as i32];
            }
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let nums = vec![1, 2, 1, 2, 6, 7, 5, 1];
        assert_eq!(
            Solution::max_sum_of_three_subarrays(nums, 2),
            vec![0, 3, 5]
        );

        let nums = vec![1, 2, 1, 2, 1, 2, 1, 2, 1];
        assert_eq!(
            Solution::max_sum_of_three_subarrays(nums, 2),
            vec![0, 2, 4]
        );
    }

    #[test]
    fn edge_cases() {
        // Minimum size: exactly three windows of length 1.
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![1, 2, 3], 1),
            vec![0, 1, 2]
        );

        // Negative numbers: pick three least-negative single elements.
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![-1, -2, -3, -4], 1),
            vec![0, 1, 2]
        );

        // All equal windows -> lexicographically smallest starts.
        assert_eq!(
            Solution::max_sum_of_three_subarrays(vec![1, 1, 1, 1, 1, 1], 2),
            vec![0, 2, 4]
        );

        // Brute-force cross-check on a random-looking small input.
        let nums = vec![4, 3, 2, 1, 5, 6, 1, 2, 3, 4];
        let k = 3usize;
        let n = nums.len();
        let mut best_sum = i64::MIN;
        let mut best_idx = vec![0usize; 3];
        for a in 0..=n - 3 * k {
            for b in a + k..=n - 2 * k {
                for c in b + k..=n - k {
                    let s1: i64 = nums[a..a + k].iter().map(|&x| x as i64).sum();
                    let s2: i64 = nums[b..b + k].iter().map(|&x| x as i64).sum();
                    let s3: i64 = nums[c..c + k].iter().map(|&x| x as i64).sum();
                    let total = s1 + s2 + s3;
                    if total > best_sum {
                        best_sum = total;
                        best_idx = vec![a, b, c];
                    }
                }
            }
        }
        let got = Solution::max_sum_of_three_subarrays(nums, k as i32);
        let got_idx: Vec<usize> = got.into_iter().map(|x| x as usize).collect();
        assert_eq!(got_idx, best_idx);
    }
}
