#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::strange_printer("aaabbb".to_string()), 2);
        assert_eq!(Solution::strange_printer("aba".to_string()), 2);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::strange_printer(String::new()), 0);
        assert_eq!(Solution::strange_printer("a".to_string()), 1);
        assert_eq!(Solution::strange_printer("aaaa".to_string()), 1);
        assert_eq!(Solution::strange_printer("abc".to_string()), 3);
        assert_eq!(Solution::strange_printer("ababa".to_string()), 3);
    }
}
