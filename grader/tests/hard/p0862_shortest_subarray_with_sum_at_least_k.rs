#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::shortest_subarray(vec![1], 1), 1);
        assert_eq!(Solution::shortest_subarray(vec![1, 2], 4), - 1);
        assert_eq!(Solution::shortest_subarray(vec![2, - 1, 2], 3), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::shortest_subarray(vec![2, - 1, 2], 2), 1);
        assert_eq!(Solution::shortest_subarray(vec![- 1], - 1), 1);
        assert_eq!(Solution::shortest_subarray(vec![- 5, - 5], - 10), 1);
        assert_eq!(Solution::shortest_subarray(vec![1, 1, 1], 3), 3);
        assert_eq!(Solution::shortest_subarray(vec![], 1), - 1);
    }
}
