#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::find_kth_number(13, 2), 10);
        assert_eq!(Solution::find_kth_number(13, 3), 11);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_kth_number(1, 1), 1);
        assert_eq!(Solution::find_kth_number(9, 9), 9);
        assert_eq!(Solution::find_kth_number(13, 1), 1);
        assert_eq!(Solution::find_kth_number(13, 13), 9);
        assert_eq!(Solution::find_kth_number(100, 1), 1);
        assert_eq!(Solution::find_kth_number(100, 100), 99);
        assert_eq!(Solution::find_kth_number(1000, 10), 106);
    }
}
