//! LeetCode 440. K-th Smallest in Lexicographical Order (Hard)
//!
//! Treat the numbers `1..=n` as a prefix tree.  At each step, count how many
//! numbers lie in the subtree of the current prefix; skip the whole subtree
//! if it is too small, otherwise descend into it.
//!
//! Time: O((log n)^2) (at most O(log n) digits times O(log n) levels per count),
//! practically O(log n).  Space: O(1).

pub struct Solution;

impl Solution {
    pub fn find_kth_number(n: i32, k: i32) -> i32 {
        let n = n as i64;
        let mut k = k as i64;
        let mut current = 1i64;

        while k > 1 {
            let steps = Self::count_steps(current, current + 1, n);
            if steps < k {
                current += 1;
                k -= steps;
            } else {
                current *= 10;
                k -= 1;
            }
        }

        current as i32
    }

    fn count_steps(mut first: i64, mut next: i64, n: i64) -> i64 {
        let mut count = 0;
        while first <= n {
            count += next.min(n + 1) - first;
            first *= 10;
            next *= 10;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::find_kth_number(13, 2), 10);
        assert_eq!(Solution::find_kth_number(13, 3), 11);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_kth_number(1, 1), 1);
        assert_eq!(Solution::find_kth_number(9, 9), 9);
        assert_eq!(Solution::find_kth_number(13, 1), 1);
        assert_eq!(Solution::find_kth_number(13, 13), 9);
        assert_eq!(Solution::find_kth_number(100, 1), 1);
        assert_eq!(Solution::find_kth_number(100, 100), 99);
        assert_eq!(Solution::find_kth_number(1000, 10), 106);
    }
}
