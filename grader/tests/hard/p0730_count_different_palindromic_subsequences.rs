#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::count_palindromic_subseq("bccb".to_string()), 6);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::count_palindromic_subseq("abcd".to_string()), 4);
    }
    #[test]
    fn example_3() {
        assert_eq!(Solution::count_palindromic_subseq("aaa".to_string()), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_palindromic_subseq("a".to_string()), 1);
        assert_eq!(Solution::count_palindromic_subseq("aa".to_string()), 2);
        assert_eq!(Solution::count_palindromic_subseq("aaaa".to_string()), 4);
        assert_eq!(Solution::count_palindromic_subseq("aba".to_string()), 4);
        assert_eq!(Solution::count_palindromic_subseq("abba".to_string()), 6);
        assert_eq!(Solution::count_palindromic_subseq("abca".to_string()), 6);
        assert_eq!(Solution::count_palindromic_subseq(String::new()), 0);
    }
}
