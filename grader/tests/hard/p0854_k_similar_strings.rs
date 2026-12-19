#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::k_similarity("ab".to_string(), "ba".to_string()), 1);
        assert_eq!(Solution::k_similarity("abc".to_string(), "bca".to_string()), 2);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::k_similarity("abc".to_string(), "abc".to_string()), 0);
        assert_eq!(Solution::k_similarity("aabb".to_string(), "bbaa".to_string()), 2);
        assert_eq!(
            Solution::k_similarity("abcdef".to_string(), "fabcde".to_string()), 5
        );
        assert_eq!(Solution::k_similarity(String::new(), String::new()), 0);
    }
}
