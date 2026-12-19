#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::split_array(vec![7, 2, 5, 10, 8], 2), 18);
        assert_eq!(Solution::split_array(vec![1, 2, 3, 4, 5], 2), 9);
        assert_eq!(Solution::split_array(vec![1, 4, 4], 3), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::split_array(vec![1], 1), 1);
        assert_eq!(Solution::split_array(vec![1, 2], 1), 3);
        assert_eq!(Solution::split_array(vec![0, 0, 0], 2), 0);
        assert_eq!(Solution::split_array(vec![5, 1, 1, 1, 1], 3), 5);
        assert_eq!(Solution::split_array(vec![1, 1, 1, 1, 1], 5), 1);
    }
}
