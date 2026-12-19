//! LeetCode 862. Shortest Subarray with Sum at Least K (Hard)
//!
//! Use prefix sums and a monotonic deque of candidate starting indices.
//! Prefix sums in the deque are strictly increasing; once a front index
//! satisfies `prefix[i] - prefix[j] >= k`, it can be removed because any
//! later endpoint would only make the subarray longer.
//! Time: O(n). Space: O(n).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn shortest_subarray(nums: Vec<i32>, k: i32) -> i32 {
        let n = nums.len();
        if n == 0 {
            return -1;
        }

        let mut prefix = Vec::with_capacity(n + 1);
        prefix.push(0i64);
        for &x in &nums {
            prefix.push(prefix.last().unwrap() + x as i64);
        }

        let k = k as i64;
        let mut deque: VecDeque<usize> = VecDeque::new();
        let mut best = n + 1;

        for i in 0..=n {
            while let Some(&j) = deque.front() {
                if prefix[i] - prefix[j] >= k {
                    best = best.min(i - j);
                    deque.pop_front();
                } else {
                    break;
                }
            }

            while let Some(&j) = deque.back() {
                if prefix[j] >= prefix[i] {
                    deque.pop_back();
                } else {
                    break;
                }
            }

            deque.push_back(i);
        }

        if best <= n {
            best as i32
        } else {
            -1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::shortest_subarray(vec![1], 1), 1);
        assert_eq!(Solution::shortest_subarray(vec![1, 2], 4), -1);
        assert_eq!(Solution::shortest_subarray(vec![2, -1, 2], 3), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::shortest_subarray(vec![2, -1, 2], 2), 1);
        assert_eq!(Solution::shortest_subarray(vec![-1], -1), 1);
        assert_eq!(Solution::shortest_subarray(vec![-5, -5], -10), 1);
        assert_eq!(Solution::shortest_subarray(vec![1, 1, 1], 3), 3);
        assert_eq!(Solution::shortest_subarray(vec![], 1), -1);
    }
}
