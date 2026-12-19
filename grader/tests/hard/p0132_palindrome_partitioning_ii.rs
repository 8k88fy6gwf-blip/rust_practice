#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::min_cut("aab".to_string()), 1);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::min_cut("a".to_string()), 0);
    }
    #[test]
    fn example_3() {
        assert_eq!(Solution::min_cut("ab".to_string()), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_cut(String::new()), 0);
        assert_eq!(Solution::min_cut("aa".to_string()), 0);
        assert_eq!(Solution::min_cut("aba".to_string()), 0);
        assert_eq!(Solution::min_cut("abbab".to_string()), 1);
        assert_eq!(Solution::min_cut("abcba".to_string()), 0);
        assert_eq!(Solution::min_cut("abacaba".to_string()), 0);
    }
}
