#[cfg(test)]
mod tests {
    use super::*;
    fn words(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }
    #[test]
    fn leetcode_examples() {
        let result = Solution::shortest_superstring(
            words(&["alex", "loves", "leetcode"]),
        );
        assert_eq!(result, "alexleetcodeloves");
        assert_eq!(result.len(), 17);
        let result = Solution::shortest_superstring(
            words(&["catg", "ctaagt", "gcta", "ttca", "atgcatc"]),
        );
        assert_eq!(result, "gctaagttcatgcatc");
        assert_eq!(result.len(), 16);
    }
    #[test]
    fn contained_duplicate_and_single_words() {
        assert_eq!(
            Solution::shortest_superstring(words(& ["ab", "b", "abc", "bc"])), "abc"
        );
        assert_eq!(Solution::shortest_superstring(words(& ["a", "a"])), "a");
        assert_eq!(Solution::shortest_superstring(words(& ["single"])), "single");
        assert_eq!(Solution::shortest_superstring(Vec::new()), "");
    }
}
