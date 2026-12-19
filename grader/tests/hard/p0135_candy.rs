#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::candy(vec![1, 0, 2]), 5);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::candy(vec![1, 2, 2]), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::candy(Vec::new()), 0);
        assert_eq!(Solution::candy(vec![5]), 1);
        assert_eq!(Solution::candy(vec![2, 2, 2]), 3);
        assert_eq!(Solution::candy(vec![1, 2, 3, 4]), 10);
        assert_eq!(Solution::candy(vec![4, 3, 2, 1]), 10);
        assert_eq!(Solution::candy(vec![1, 3, 2, 2, 1]), 7);
    }
}
