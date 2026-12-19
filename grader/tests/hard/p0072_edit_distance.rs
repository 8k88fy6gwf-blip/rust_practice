#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::min_distance("horse".to_string(), "ros".to_string()), 3);
        assert_eq!(
            Solution::min_distance("intention".to_string(), "execution".to_string()), 5
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_distance("".to_string(), "".to_string()), 0);
        assert_eq!(Solution::min_distance("abc".to_string(), "".to_string()), 3);
        assert_eq!(Solution::min_distance("".to_string(), "abc".to_string()), 3);
        assert_eq!(Solution::min_distance("abc".to_string(), "abc".to_string()), 0);
        assert_eq!(Solution::min_distance("a".to_string(), "b".to_string()), 1);
        assert_eq!(
            Solution::min_distance("kitten".to_string(), "sitting".to_string()), 3
        );
    }
}
