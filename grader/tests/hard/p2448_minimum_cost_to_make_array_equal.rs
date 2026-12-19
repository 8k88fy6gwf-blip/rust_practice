#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::min_cost(vec![1, 3, 5, 2], vec![2, 3, 1, 14]), 8);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::min_cost(vec![2, 2, 2, 2, 2], vec![4, 2, 8, 1, 3]), 0);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_cost(vec![7], vec![9]), 0);
        assert_eq!(Solution::min_cost(vec![0, 10], vec![1, 1]), 10);
        assert_eq!(Solution::min_cost(vec![1, 100], vec![100, 1]), 99);
    }
}
