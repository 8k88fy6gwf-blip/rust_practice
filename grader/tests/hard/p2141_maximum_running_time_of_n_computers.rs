#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::max_run_time(2, vec![3, 3, 3]), 4);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::max_run_time(2, vec![1, 1, 1, 1]), 2);
    }
    #[test]
    fn example_3() {
        assert_eq!(Solution::max_run_time(3, vec![10, 10, 3, 5]), 8);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_run_time(1, vec![5]), 5);
        assert_eq!(Solution::max_run_time(1, vec![2, 2]), 4);
        assert_eq!(Solution::max_run_time(2, vec![1, 1]), 1);
    }
}
