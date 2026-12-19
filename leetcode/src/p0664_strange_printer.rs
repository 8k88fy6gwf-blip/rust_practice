//! LeetCode 664. Strange Printer (Hard)
//!
//! Interval DP: `dp[i][j]` is the minimum number of turns to print `s[i..=j]`.
//! Start by printing `s[i]` separately (`dp[i+1][j] + 1`), then if `s[k] == s[i]`
//! for some `k > i`, print `s[i]` together with `s[k]` in the same turn:
//! `dp[i+1][k-1] + dp[k][j]`.
//! Time O(n^3), space O(n^2).

pub struct Solution;

impl Solution {
    pub fn strange_printer(s: String) -> i32 {
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len();
        if n == 0 {
            return 0;
        }

        let mut dp = vec![vec![0i32; n]; n];
        for i in 0..n {
            dp[i][i] = 1;
        }

        for len in 2..=n {
            for i in 0..=n - len {
                let j = i + len - 1;
                // Print s[i] on its own turn.
                dp[i][j] = dp[i + 1][j] + 1;
                // Merge the printing of s[i] with a matching s[k].
                for k in i + 1..=j {
                    if chars[k] == chars[i] {
                        let middle = if k > i + 1 { dp[i + 1][k - 1] } else { 0 };
                        let cand = middle + dp[k][j];
                        if cand < dp[i][j] {
                            dp[i][j] = cand;
                        }
                    }
                }
            }
        }

        dp[0][n - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::strange_printer("aaabbb".to_string()), 2);
        assert_eq!(Solution::strange_printer("aba".to_string()), 2);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::strange_printer(String::new()), 0);
        assert_eq!(Solution::strange_printer("a".to_string()), 1);
        assert_eq!(Solution::strange_printer("aaaa".to_string()), 1);
        assert_eq!(Solution::strange_printer("abc".to_string()), 3);
        assert_eq!(Solution::strange_printer("ababa".to_string()), 3);
    }
}
