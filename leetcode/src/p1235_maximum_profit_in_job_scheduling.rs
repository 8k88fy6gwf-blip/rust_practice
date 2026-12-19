//! LeetCode 1235. Maximum Profit in Job Scheduling (Hard)
//!
//! Sort jobs by end time and use DP with binary search over compatible
//! prefixes: dp[i] = best profit using the first i sorted jobs.
//! Time: O(n log n). Space: O(n).

pub struct Solution;

impl Solution {
    pub fn job_scheduling(start_time: Vec<i32>, end_time: Vec<i32>, profit: Vec<i32>) -> i32 {
        let mut jobs: Vec<(i32, i32, i32)> = start_time
            .into_iter()
            .zip(end_time)
            .zip(profit)
            .map(|((s, e), p)| (e, s, p))
            .collect();
        jobs.sort_unstable();

        let n = jobs.len();
        let ends: Vec<i32> = jobs.iter().map(|&(e, _, _)| e).collect();
        let mut dp = vec![0i64; n + 1];

        for i in 0..n {
            let (_, start, gain) = jobs[i];
            // Number of jobs among the first i that finish by this start time.
            let compatible = ends[..i].partition_point(|&end| end <= start);
            dp[i + 1] = dp[i].max(dp[compatible] + gain as i64);
        }

        dp[n] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let start = vec![1, 2, 3, 3];
        let end = vec![3, 4, 5, 6];
        let profit = vec![50, 10, 40, 70];
        assert_eq!(Solution::job_scheduling(start, end, profit), 120);
    }

    #[test]
    fn example_2() {
        let start = vec![1, 2, 3, 4, 6];
        let end = vec![3, 5, 10, 6, 9];
        let profit = vec![20, 20, 100, 70, 60];
        assert_eq!(Solution::job_scheduling(start, end, profit), 150);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::job_scheduling(vec![], vec![], vec![]), 0);
        assert_eq!(Solution::job_scheduling(vec![5], vec![9], vec![42]), 42);
        // Back-to-back jobs are compatible (end == next start):
        // [1,3] (10) followed by [3,8] (100) gives 110.
        assert_eq!(
            Solution::job_scheduling(vec![1, 3, 3], vec![3, 5, 8], vec![10, 20, 100]),
            110
        );
        assert_eq!(
            Solution::job_scheduling(vec![1, 3], vec![3, 5], vec![10, 20]),
            30
        );
    }
}
