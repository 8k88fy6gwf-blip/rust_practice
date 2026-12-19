#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::minimum_time_required(vec![3, 2, 3], 3), 3);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::minimum_time_required(vec![1, 2, 4, 7, 8], 2), 11);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::minimum_time_required(vec![5], 1), 5);
        assert_eq!(Solution::minimum_time_required(vec![1, 2, 3], 1), 6);
        assert_eq!(Solution::minimum_time_required(vec![4, 1, 2], 5), 4);
        assert_eq!(Solution::minimum_time_required(vec![8, 8, 8, 8], 4), 8);
    }
}
