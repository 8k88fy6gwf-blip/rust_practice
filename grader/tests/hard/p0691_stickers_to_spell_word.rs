#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let stickers = vec![
            "with".to_string(), "example".to_string(), "science".to_string(),
        ];
        assert_eq!(Solution::min_stickers(stickers, "thehat".to_string()), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_stickers(vec!["a".to_string()], "a".to_string()), 1);
        assert_eq!(Solution::min_stickers(vec!["a".to_string()], "aaa".to_string()), 3);
        assert_eq!(
            Solution::min_stickers(vec!["ab".to_string(), "a".to_string()], "aba"
            .to_string()), 2
        );
        assert_eq!(
            Solution::min_stickers(vec!["ab".to_string(), "ba".to_string()], "ab"
            .to_string()), 1
        );
        assert_eq!(
            Solution::min_stickers(vec!["notice".to_string(), "possible".to_string()],
            "basic".to_string()), - 1
        );
        assert_eq!(
            Solution::min_stickers(vec!["aaab".to_string()], "aaa".to_string()), 1
        );
        assert_eq!(
            Solution::min_stickers(vec!["aaab".to_string()], "aaaa".to_string()), 2
        );
    }
}
