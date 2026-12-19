#[cfg(test)]
mod tests {
    use super::*;
    fn sorted(words: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = words.iter().map(|s| s.to_string()).collect();
        v.sort();
        v
    }
    #[test]
    fn leetcode_examples() {
        let words = vec![
            "cat", "cats", "catsdogcats", "dog", "dogcatsdog", "hippopotamuses", "rat",
            "ratcatdogcat",
        ]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(
            Solution::find_all_concatenated_words(words), sorted(& ["catsdogcats",
            "dogcatsdog", "ratcatdogcat"])
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::find_all_concatenated_words(vec![]), Vec::< String >::new()
        );
        assert_eq!(
            Solution::find_all_concatenated_words(vec!["a".to_string()]), Vec::< String
            >::new()
        );
        assert_eq!(
            Solution::find_all_concatenated_words(vec!["a", "b", "ab", "abc"]
            .into_iter().map(String::from).collect()), sorted(& ["ab"])
        );
        assert_eq!(
            Solution::find_all_concatenated_words(vec!["a", "aa", "aaa", "aaaa"]
            .into_iter().map(String::from).collect()), sorted(& ["aa", "aaa", "aaaa"])
        );
    }
}
