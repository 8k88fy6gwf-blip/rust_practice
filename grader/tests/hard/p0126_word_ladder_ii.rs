#[cfg(test)]
mod tests {
    use super::*;
    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }
    #[test]
    fn example_1() {
        let result = Solution::find_ladders(
            "hit".to_string(),
            "cog".to_string(),
            strings(&["hot", "dot", "dog", "lot", "log", "cog"]),
        );
        let mut expected = vec![
            strings(& ["hit", "hot", "dot", "dog", "cog"]), strings(& ["hit", "hot",
            "lot", "log", "cog"]),
        ];
        expected.sort();
        assert_eq!(result, expected);
    }
    #[test]
    fn example_2() {
        let result = Solution::find_ladders(
            "hit".to_string(),
            "cog".to_string(),
            strings(&["hot", "dot", "dog", "lot", "log"]),
        );
        assert!(result.is_empty());
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::find_ladders("hit".to_string(), "hot".to_string(), strings(&
            ["hot"])), vec![strings(& ["hit", "hot"])]
        );
        assert_eq!(
            Solution::find_ladders("a".to_string(), "a".to_string(), strings(& ["a"])),
            vec![strings(& ["a"])]
        );
        assert!(
            Solution::find_ladders("hit".to_string(), "cog".to_string(), Vec::new())
            .is_empty()
        );
    }
    #[test]
    fn multiple_paths_with_shared_prefixes() {
        let result = Solution::find_ladders(
            "red".to_string(),
            "tax".to_string(),
            strings(&["ted", "tex", "red", "tax", "tad", "den", "rex", "pee"]),
        );
        let mut expected = vec![
            strings(& ["red", "ted", "tad", "tax"]), strings(& ["red", "ted", "tex",
            "tax"]), strings(& ["red", "rex", "tex", "tax"]),
        ];
        expected.sort();
        assert_eq!(result, expected);
    }
}
