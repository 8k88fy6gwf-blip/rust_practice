//! LeetCode 2448. Minimum Cost to Make Array Equal (Hard)
//!
//! The cost function sum |nums[i] - x| * cost[i] is minimized at a weighted
//! median of nums. Sort by value, locate the first value whose cumulative
//! weight reaches half of the total, then evaluate the cost in one pass.
//! Time: O(n log n). Space: O(n).

pub struct Solution;

impl Solution {
    pub fn min_cost(nums: Vec<i32>, cost: Vec<i32>) -> i64 {
        let mut pairs: Vec<(i32, i32)> = nums.into_iter().zip(cost).collect();
        pairs.sort_unstable();

        let total_weight: i64 = pairs.iter().map(|&(_, c)| c as i64).sum();
        let mut prefix_weight = 0i64;
        let mut median = pairs[0].0;
        for &(value, weight) in &pairs {
            prefix_weight += weight as i64;
            if prefix_weight * 2 >= total_weight {
                median = value;
                break;
            }
        }

        pairs
            .iter()
            .map(|&(value, weight)| {
                (value as i64 - median as i64).abs() * weight as i64
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            Solution::min_cost(vec![1, 3, 5, 2], vec![2, 3, 1, 14]),
            8
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Solution::min_cost(vec![2, 2, 2, 2, 2], vec![4, 2, 8, 1, 3]),
            0
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_cost(vec![7], vec![9]), 0);
        assert_eq!(Solution::min_cost(vec![0, 10], vec![1, 1]), 10);
        // Weighted median is at the heavily weighted left endpoint.
        assert_eq!(Solution::min_cost(vec![1, 100], vec![100, 1]), 99);
    }
}
