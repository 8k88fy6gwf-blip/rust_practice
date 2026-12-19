#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::longest_dup_substring("banana".into()), "ana");
        assert_eq!(Solution::longest_dup_substring("abcd".into()), "");
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::longest_dup_substring("aaaaa".into()), "aaaa");
        assert_eq!(Solution::longest_dup_substring("ababa".into()), "aba");
        assert_eq!(Solution::longest_dup_substring("aa".into()), "a");
        assert_eq!(Solution::longest_dup_substring("a".into()), "");
        assert_eq!(Solution::longest_dup_substring("abcabcabdabcabc".into()), "abcabc");
    }
}
