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
            Solution::shortest_common_supersequence("abac".into(), "cab".into()), "cabac"
        );
        assert_eq!(
            Solution::shortest_common_supersequence("aaaaaaaa".into(), "aaaaaaaa"
            .into()), "aaaaaaaa"
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::shortest_common_supersequence("abc".into(), "def".into()).len(), 6
        );
        let result = Solution::shortest_common_supersequence("abc".into(), "def".into());
        assert!(is_subsequence("abc", & result));
        assert!(is_subsequence("def", & result));
        assert_eq!(
            Solution::shortest_common_supersequence("ab".into(), "b".into()), "ab"
        );
        assert_eq!(
            Solution::shortest_common_supersequence("".into(), "xyz".into()), "xyz"
        );
    }
}
