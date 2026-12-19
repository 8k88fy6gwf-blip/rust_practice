#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn examples() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, - 1, - 3, 5, 3, 6, 7], 3), vec![3, 3,
            5, 5, 6, 7]
        );
        assert_eq!(Solution::max_sliding_window(vec![1, - 1], 1), vec![1, - 1]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, - 1], 5), Vec::< i32 >::new()
        );
        assert_eq!(Solution::max_sliding_window(vec![9, 11], 2), vec![11]);
        assert_eq!(Solution::max_sliding_window(vec![4, 3, 2, 1], 2), vec![4, 3, 2]);
        assert!(Solution::max_sliding_window(vec![], 3).is_empty());
    }
}
