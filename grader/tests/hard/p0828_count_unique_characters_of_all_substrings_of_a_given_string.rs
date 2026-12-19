#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::unique_letter_string("ABC".to_string()), 10);
        assert_eq!(Solution::unique_letter_string("ABA".to_string()), 8);
        assert_eq!(Solution::unique_letter_string("LEETCODE".to_string()), 92);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::unique_letter_string("A".to_string()), 1);
        assert_eq!(Solution::unique_letter_string("AAAA".to_string()), 4);
        assert_eq!(Solution::unique_letter_string("ABAB".to_string()), 12);
        assert_eq!(Solution::unique_letter_string(String::new()), 0);
    }
}
