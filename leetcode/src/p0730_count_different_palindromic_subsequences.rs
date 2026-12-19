//! LeetCode 0730. Count Different Palindromic Subsequences (Hard)
//!
//! Interval DP: `dp[i][j]` counts distinct non-empty palindromic subsequences in
//! `s[i..=j]`. Equal ends add `2 * dp[i+1][j-1]` adjusted by the first/last
//! matching inner occurrences, while unequal ends use inclusion-exclusion.
//! Time O(n^2), space O(n^2).

pub struct Solution;

const MOD: i64 = 1_000_000_007;

impl Solution {
    pub fn count_palindromic_subseq(s: String) -> i32 {
        let bytes = s.as_bytes();
        let n = bytes.len();
        if n == 0 {
            return 0;
        }

        let mut next_same = vec![n; n];
        let mut last = [n; 256];
        for i in (0..n).rev() {
            let c = bytes[i] as usize;
            next_same[i] = last[c];
            last[c] = i;
        }

        let mut prev_same = vec![n; n];
        let mut last = [n; 256];
        for i in 0..n {
            let c = bytes[i] as usize;
            prev_same[i] = last[c];
            last[c] = i;
        }

        let mut dp = vec![vec![0i64; n]; n];
        for i in 0..n {
            dp[i][i] = 1;
        }

        for len in 2..=n {
            for i in 0..=n - len {
                let j = i + len - 1;
                let inner = if i + 1 <= j - 1 { dp[i + 1][j - 1] } else { 0 };

                let value = if bytes[i] != bytes[j] {
                    let shared = if i + 1 <= j - 1 { dp[i + 1][j - 1] } else { 0 };
                    dp[i + 1][j] + dp[i][j - 1] - shared
                } else {
                    let first = next_same[i];
                    if first == j {
                        2 * inner + 2
                    } else if first == prev_same[j] {
                        2 * inner + 1
                    } else {
                        let last_inner = prev_same[j];
                        let overlap = if first + 1 <= last_inner - 1 {
                            dp[first + 1][last_inner - 1]
                        } else {
                            0
                        };
                        2 * inner - overlap
                    }
                };
                dp[i][j] = value.rem_euclid(MOD);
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
        assert_eq!(
            Solution::count_palindromic_subseq("bccb".to_string()),
            6
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Solution::count_palindromic_subseq("abcd".to_string()),
            4
        );
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::count_palindromic_subseq("aaa".to_string()), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_palindromic_subseq("a".to_string()), 1);
        assert_eq!(Solution::count_palindromic_subseq("aa".to_string()), 2);
        assert_eq!(Solution::count_palindromic_subseq("aaaa".to_string()), 4);
        assert_eq!(Solution::count_palindromic_subseq("aba".to_string()), 4);
        assert_eq!(Solution::count_palindromic_subseq("abba".to_string()), 6);
        assert_eq!(Solution::count_palindromic_subseq("abca".to_string()), 6);
        assert_eq!(Solution::count_palindromic_subseq(String::new()), 0);
    }
}
