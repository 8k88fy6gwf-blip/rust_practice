#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::maximum_gap(vec![3, 6, 9, 1]), 3);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::maximum_gap(vec![10]), 0);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::maximum_gap(Vec::new()), 0);
        assert_eq!(Solution::maximum_gap(vec![1, 1, 1, 1]), 0);
        assert_eq!(Solution::maximum_gap(vec![1, 3, 6, 10]), 4);
        assert_eq!(Solution::maximum_gap(vec![5, 4, 3, 2, 1]), 1);
        assert_eq!(Solution::maximum_gap(vec![1, 100]), 99);
        assert_eq!(Solution::maximum_gap(vec![0, 1_000_000_000]), 1_000_000_000);
    }
}
