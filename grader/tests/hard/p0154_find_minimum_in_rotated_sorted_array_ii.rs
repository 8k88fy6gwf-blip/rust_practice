#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::find_min(vec![1, 3, 5]), 1);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::find_min(vec![2, 2, 2, 0, 1]), 0);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_min(vec![5]), 5);
        assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
        assert_eq!(Solution::find_min(vec![1, 1]), 1);
        assert_eq!(Solution::find_min(vec![2, 2, 2]), 2);
        assert_eq!(Solution::find_min(vec![1, 1, 0]), 0);
        assert_eq!(Solution::find_min(vec![1, 1, 1, 0, 1]), 0);
        assert_eq!(Solution::find_min(vec![10, 1, 10, 10, 10]), 1);
    }
}
