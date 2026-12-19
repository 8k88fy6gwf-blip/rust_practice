//! LeetCode 312. Burst Balloons (Hard)
//!
//! Think in reverse: for an interval, choose which balloon is burst *last*.
//! Padding with sentinel balloons of value 1 bounds every interval, giving the
//! interval DP `dp[i][j] = max_k dp[i][k] + dp[k][j] + a[i] * a[k] * a[j]`.
//! Time O(n^3), space O(n^2).

pub struct Solution;

impl Solution {
    pub fn max_coins(nums: Vec<i32>) -> i32 {
        let mut a = Vec::with_capacity(nums.len() + 2);
        a.push(1);
        a.extend(nums);
        a.push(1);

        let n = a.len();
        let mut dp = vec![vec![0i64; n]; n];

        for len in 2..n {
            for i in 0..n - len {
                let j = i + len;
                let mut best = i64::MIN;
                for k in (i + 1)..j {
                    let cand = dp[i][k]
                        + dp[k][j]
                        + a[i] as i64 * a[k] as i64 * a[j] as i64;
                    if cand > best {
                        best = cand;
                    }
                }
                dp[i][j] = best;
            }
        }

        dp[0][n - 1] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::max_coins(vec![3, 1, 5, 8]), 167);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::max_coins(vec![1, 5]), 10);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_coins(vec![]), 0);
        assert_eq!(Solution::max_coins(vec![7]), 7);
        assert_eq!(Solution::max_coins(vec![0]), 0);
        assert_eq!(Solution::max_coins(vec![1, 1, 1]), 3);
        assert_eq!(Solution::max_coins(vec![-1, -2]), 1);
    }
}
