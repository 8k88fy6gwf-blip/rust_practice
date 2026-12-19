#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 0]), 3);
        assert_eq!(Solution::first_missing_positive(vec![3, 4, - 1, 1]), 2);
        assert_eq!(Solution::first_missing_positive(vec![7, 8, 9, 11, 12]), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::first_missing_positive(vec![]), 1);
        assert_eq!(Solution::first_missing_positive(vec![1]), 2);
        assert_eq!(Solution::first_missing_positive(vec![2]), 1);
        assert_eq!(Solution::first_missing_positive(vec![1, 1]), 2);
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 3]), 4);
        assert_eq!(Solution::first_missing_positive(vec![- 10, 0, 10, 2, 1]), 3);
    }
}
