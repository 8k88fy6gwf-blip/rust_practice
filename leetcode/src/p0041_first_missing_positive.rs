//! LeetCode 41. First Missing Positive (Hard)
//!
//! Cyclic placement: put each value `v` in `1..=n` at index `v - 1`, then the
//! first index whose value is not `index + 1` gives the answer.
//! Time: O(n), Space: O(1).

pub struct Solution;

impl Solution {
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        let mut a = nums;
        let n = a.len() as i32;

        for i in 0..a.len() {
            while a[i] > 0 && a[i] <= n {
                let j = (a[i] - 1) as usize;
                if a[j] == a[i] {
                    break;
                }
                a.swap(i, j);
            }
        }

        for (i, &v) in a.iter().enumerate() {
            if v != i as i32 + 1 {
                return i as i32 + 1;
            }
        }
        n + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 0]), 3);
        assert_eq!(Solution::first_missing_positive(vec![3, 4, -1, 1]), 2);
        assert_eq!(
            Solution::first_missing_positive(vec![7, 8, 9, 11, 12]),
            1
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::first_missing_positive(vec![]), 1);
        assert_eq!(Solution::first_missing_positive(vec![1]), 2);
        assert_eq!(Solution::first_missing_positive(vec![2]), 1);
        assert_eq!(Solution::first_missing_positive(vec![1, 1]), 2);
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 3]), 4);
        assert_eq!(
            Solution::first_missing_positive(vec![-10, 0, 10, 2, 1]),
            3
        );
    }
}
