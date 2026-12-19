//! LeetCode 2141. Maximum Running Time of N Computers (Hard)
//!
//! Binary search the running time t. It is achievable iff the batteries can
//! supply at least n * t total energy while each battery contributes at most
//! t (one computer at a time): sum(min(battery, t)) >= n * t.
//! Time: O(b log(sum(batteries))). Space: O(1).

pub struct Solution;

impl Solution {
    pub fn max_run_time(n: i32, batteries: Vec<i32>) -> i64 {
        let n = n as i64;
        let total: i64 = batteries.iter().map(|&b| b as i64).sum();
        let mut low = 0i64;
        let mut high = total / n;

        while low < high {
            let mid = low + (high - low + 1) / 2;
            let available: i64 = batteries.iter().map(|&b| (b as i64).min(mid)).sum();
            if available >= n * mid {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::max_run_time(2, vec![3, 3, 3]), 4);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::max_run_time(2, vec![1, 1, 1, 1]), 2);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::max_run_time(3, vec![10, 10, 3, 5]), 8);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_run_time(1, vec![5]), 5);
        assert_eq!(Solution::max_run_time(1, vec![2, 2]), 4);
        assert_eq!(Solution::max_run_time(2, vec![1, 1]), 1);
    }
}
