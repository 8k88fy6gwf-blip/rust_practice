#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn examples() {
        assert_eq!(Solution::max_profit(2, vec![2, 4, 1]), 2);
        assert_eq!(Solution::max_profit(2, vec![3, 2, 6, 5, 0, 3]), 7);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_profit(0, vec![1, 2, 3]), 0);
        assert_eq!(Solution::max_profit(2, vec![1]), 0);
        assert_eq!(Solution::max_profit(0, vec![]), 0);
        assert_eq!(Solution::max_profit(1, vec![7, 6, 4, 3, 1]), 0);
        assert_eq!(Solution::max_profit(100, vec![1, 2, 3, 4, 5]), 4);
        assert_eq!(Solution::max_profit(1, vec![3, 3, 5, 0, 0, 3, 1, 4]), 4);
    }
}
