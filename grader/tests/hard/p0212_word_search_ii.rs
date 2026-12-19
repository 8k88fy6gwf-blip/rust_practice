#[cfg(test)]
mod tests {
    use super::Solution;
    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }
    #[test]
    fn example_1() {
        let board = vec![
            vec!['o', 'a', 'a', 'n'], vec!['e', 't', 'a', 'e'], vec!['i', 'h', 'k', 'r'],
            vec!['i', 'f', 'l', 'v'],
        ];
        let words = vec!["oath", "pea", "eat", "rain"]
            .into_iter()
            .map(String::from)
            .collect();
        let expected = vec!["eat".to_string(), "oath".to_string()];
        assert_eq!(sorted(Solution::find_words(board, words)), expected);
    }
    #[test]
    fn example_2() {
        let board = vec![vec!['a', 'b'], vec!['c', 'd']];
        let words = vec!["abcb"].into_iter().map(String::from).collect();
        assert!(Solution::find_words(board, words).is_empty());
    }
    #[test]
    fn edge_cases() {
        assert!(Solution::find_words(vec![], vec!["a".into()]).is_empty());
        let board = vec![vec!['a']];
        assert_eq!(
            Solution::find_words(board, vec!["a".into(), "aa".into()]), vec!["a"
            .to_string()]
        );
        let board = vec![vec!['a', 'a']];
        assert_eq!(
            sorted(Solution::find_words(board, vec!["a".into(), "aa".into(), "aaa"
            .into()])), vec!["a".to_string(), "aa".to_string()]
        );
    }
}
