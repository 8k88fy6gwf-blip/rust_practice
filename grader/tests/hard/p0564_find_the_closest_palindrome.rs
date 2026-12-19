#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::nearest_palindromic("123".to_string()), "121");
        assert_eq!(Solution::nearest_palindromic("1".to_string()), "0");
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::nearest_palindromic("10".to_string()), "9");
        assert_eq!(Solution::nearest_palindromic("11".to_string()), "9");
        assert_eq!(Solution::nearest_palindromic("99".to_string()), "101");
        assert_eq!(Solution::nearest_palindromic("999".to_string()), "1001");
        assert_eq!(Solution::nearest_palindromic("998".to_string()), "999");
        assert_eq!(Solution::nearest_palindromic("100".to_string()), "99");
        assert_eq!(Solution::nearest_palindromic("1000".to_string()), "999");
        assert_eq!(Solution::nearest_palindromic("1234".to_string()), "1221");
        assert_eq!(Solution::nearest_palindromic("12932".to_string()), "12921");
        assert_eq!(Solution::nearest_palindromic("12120".to_string()), "12121");
        assert_eq!(Solution::nearest_palindromic("2".to_string()), "1");
        assert_eq!(Solution::nearest_palindromic("9".to_string()), "8");
    }
    #[test]
    fn brute_force_small() {
        fn is_pal(x: i128) -> bool {
            let s = x.to_string();
            s == s.chars().rev().collect::<String>()
        }
        for n in 1i128..=2000 {
            let mut lo = n - 1;
            while !is_pal(lo) {
                lo -= 1;
            }
            let mut hi = n + 1;
            while !is_pal(hi) {
                hi += 1;
            }
            let expected = if n - lo <= hi - n { lo } else { hi };
            assert_eq!(
                Solution::nearest_palindromic(n.to_string()), expected.to_string(),
                "n = {}", n
            );
        }
    }
}
