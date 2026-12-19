//! LeetCode 315. Count of Smaller Numbers After Self (Hard)
//!
//! Compress values and sweep right to left while maintaining a Fenwick tree of
//! seen values. For each element, query how many seen values are strictly
//! smaller, then insert it.
//! Time O(n log n), space O(n).

pub struct Solution;

impl Solution {
    pub fn count_smaller(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut sorted = nums.clone();
        sorted.sort_unstable();
        sorted.dedup();
        let m = sorted.len();

        let mut bit = vec![0i32; m + 1];
        let mut counts = vec![0i32; n];

        for i in (0..n).rev() {
            // 1-based rank of nums[i]; query prefix of strictly smaller ranks.
            let idx = sorted.partition_point(|&x| x < nums[i]) + 1;

            let mut sum = 0i32;
            let mut p = idx - 1;
            while p > 0 {
                sum += bit[p];
                p -= p & p.wrapping_neg();
            }
            counts[i] = sum;

            let mut p = idx;
            while p <= m {
                bit[p] += 1;
                p += p & p.wrapping_neg();
            }
        }

        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::count_smaller(vec![5, 2, 6, 1]), vec![2, 1, 1, 0]);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::count_smaller(vec![-1, -1]), vec![0, 0]);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_smaller(vec![]), Vec::<i32>::new());
        assert_eq!(Solution::count_smaller(vec![1]), vec![0]);
        assert_eq!(Solution::count_smaller(vec![3, 2, 1]), vec![2, 1, 0]);
        assert_eq!(Solution::count_smaller(vec![1, 2, 3]), vec![0, 0, 0]);
    }
}
