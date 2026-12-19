#[cfg(test)]
mod tests {
    use super::*;
    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }
    #[test]
    fn example_1() {
        let result = Solution::word_break(
            "catsanddog".to_string(),
            strings(&["cat", "cats", "and", "sand", "dog"]),
        );
        let mut expected = vec!["cats and dog".to_string(), "cat sand dog".to_string()];
        expected.sort();
        assert_eq!(result, expected);
    }
    #[test]
    fn example_2() {
        let result = Solution::word_break(
            "pineapplepenapple".to_string(),
            strings(&["apple", "pen", "applepen", "pine", "pineapple"]),
        );
        let mut expected = strings(
            &["pine apple pen apple", "pine applepen apple", "pineapple pen apple"],
        );
        expected.sort();
        assert_eq!(result, expected);
    }
    #[test]
    fn example_3() {
        let result = Solution::word_break(
            "catsandog".to_string(),
            strings(&["cats", "dog", "sand", "and", "cat"]),
        );
        assert!(result.is_empty());
    }
    #[test]
    fn edge_cases() {
        assert!(Solution::word_break("abc".to_string(), Vec::new()).is_empty());
        assert_eq!(
            Solution::word_break("a".to_string(), strings(& ["a"])), vec!["a"
            .to_string()]
        );
        assert_eq!(
            Solution::word_break("aa".to_string(), strings(& ["a", "a"])), vec!["a a"
            .to_string()]
        );
        let mut result = Solution::word_break("aaaa".to_string(), strings(&["a", "aa"]));
        let mut expected = strings(&["a a a a", "a a aa", "a aa a", "aa a a", "aa aa"]);
        result.sort();
        expected.sort();
        assert_eq!(result, expected);
    }
}
