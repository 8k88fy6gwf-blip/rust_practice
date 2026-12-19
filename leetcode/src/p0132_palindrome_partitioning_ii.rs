//! LeetCode 0132. Palindrome Partitioning II (Hard)
//!
//! Precompute which substrings are palindromes, then run a prefix DP where
//! `dp[i]` is the minimum cuts needed for the first `i` characters.
//! Time O(n^2), space O(n^2).

pub struct Solution;

impl Solution {
    pub fn min_cut(s: String) -> i32 {
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len();
        if n <= 1 {
            return 0;
        }

        let mut is_pal = vec![vec![false; n]; n];
        for left in (0..n).rev() {
            is_pal[left][left] = true;
            for right in left + 1..n {
                if chars[left] == chars[right]
                    && (right - left == 1 || is_pal[left + 1][right - 1])
                {
                    is_pal[left][right] = true;
                }
            }
        }

        // dp[i] = minimum cuts for the prefix of length i; dp[0] = -1 allows
        // a palindrome starting at index 0 to cost zero cuts.
        let mut dp = vec![0i32; n + 1];
        dp[0] = -1;
        for end in 1..=n {
            dp[end] = end as i32 - 1;
            for start in 0..end {
                if is_pal[start][end - 1] {
                    dp[end] = dp[end].min(dp[start] + 1);
                }
            }
        }

        dp[n]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::min_cut("aab".to_string()), 1);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::min_cut("a".to_string()), 0);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::min_cut("ab".to_string()), 1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_cut(String::new()), 0);
        assert_eq!(Solution::min_cut("aa".to_string()), 0);
        assert_eq!(Solution::min_cut("aba".to_string()), 0);
        assert_eq!(Solution::min_cut("abbab".to_string()), 1);
        assert_eq!(Solution::min_cut("abcba".to_string()), 0);
        assert_eq!(Solution::min_cut("abacaba".to_string()), 0);
    }
}
