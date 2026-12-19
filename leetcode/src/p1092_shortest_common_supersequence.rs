//! LeetCode 1092. Shortest Common Supersequence (Hard)
//!
//! A shortest common supersequence has length |a| + |b| - LCS(a, b). Compute
//! the LCS table, then walk backwards merging equal characters once and
//! taking the next character from the side whose LCS value is larger.
//! Time O(n * m), space O(n * m).

pub struct Solution;

impl Solution {
    pub fn shortest_common_supersequence(str1: String, str2: String) -> String {
        let a: Vec<char> = str1.chars().collect();
        let b: Vec<char> = str2.chars().collect();
        let n = a.len();
        let m = b.len();

        let mut lcs = vec![vec![0u32; m + 1]; n + 1];
        for i in 1..=n {
            for j in 1..=m {
                lcs[i][j] = if a[i - 1] == b[j - 1] {
                    lcs[i - 1][j - 1] + 1
                } else {
                    lcs[i - 1][j].max(lcs[i][j - 1])
                };
            }
        }

        let mut result = Vec::with_capacity(n + m);
        let mut i = n;
        let mut j = m;
        while i > 0 || j > 0 {
            if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
                result.push(a[i - 1]);
                i -= 1;
                j -= 1;
            } else if i > 0 && (j == 0 || lcs[i - 1][j] >= lcs[i][j - 1]) {
                result.push(a[i - 1]);
                i -= 1;
            } else {
                result.push(b[j - 1]);
                j -= 1;
            }
        }
        result.reverse();
        result.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_subsequence(sub: &str, full: &str) -> bool {
        let mut chars = full.chars();
        sub.chars().all(|ch| chars.any(|other| other == ch))
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::shortest_common_supersequence("abac".into(), "cab".into()),
            "cabac"
        );
        assert_eq!(
            Solution::shortest_common_supersequence("aaaaaaaa".into(), "aaaaaaaa".into()),
            "aaaaaaaa"
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::shortest_common_supersequence("abc".into(), "def".into()).len(),
            6
        );
        let result = Solution::shortest_common_supersequence("abc".into(), "def".into());
        assert!(is_subsequence("abc", &result));
        assert!(is_subsequence("def", &result));

        assert_eq!(
            Solution::shortest_common_supersequence("ab".into(), "b".into()),
            "ab"
        );
        assert_eq!(
            Solution::shortest_common_supersequence("".into(), "xyz".into()),
            "xyz"
        );
    }
}
