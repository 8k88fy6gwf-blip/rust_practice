#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::count_range_sum(vec![- 2, 5, - 1], - 2, 2), 3);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::count_range_sum(vec![0], 0, 0), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_range_sum(vec![0, 0], 0, 0), 3);
        assert_eq!(Solution::count_range_sum(vec![1, 2, 3], 3, 3), 2);
        assert_eq!(Solution::count_range_sum(vec![], - 1, 1), 0);
        assert_eq!(
            Solution::count_range_sum(vec![2147483647, 2147483647], 0, i32::MAX), 2
        );
    }
}
