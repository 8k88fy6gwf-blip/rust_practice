//! LeetCode 0135. Candy (Hard)
//!
//! Two greedy passes: left-to-right enforces the increasing-rating constraint,
//! right-to-left enforces the decreasing-rating constraint by raising counts.
//! Time O(n), space O(n).

pub struct Solution;

impl Solution {
    pub fn candy(ratings: Vec<i32>) -> i32 {
        let n = ratings.len();
        if n == 0 {
            return 0;
        }

        let mut candies = vec![1i32; n];
        for i in 1..n {
            if ratings[i] > ratings[i - 1] {
                candies[i] = candies[i - 1] + 1;
            }
        }
        for i in (0..n - 1).rev() {
            if ratings[i] > ratings[i + 1] {
                candies[i] = candies[i].max(candies[i + 1] + 1);
            }
        }

        candies.into_iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::candy(vec![1, 0, 2]), 5);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::candy(vec![1, 2, 2]), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::candy(Vec::new()), 0);
        assert_eq!(Solution::candy(vec![5]), 1);
        assert_eq!(Solution::candy(vec![2, 2, 2]), 3);
        assert_eq!(Solution::candy(vec![1, 2, 3, 4]), 10);
        assert_eq!(Solution::candy(vec![4, 3, 2, 1]), 10);
        assert_eq!(Solution::candy(vec![1, 3, 2, 2, 1]), 7);
    }
}
