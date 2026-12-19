#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::count_smaller(vec![5, 2, 6, 1]), vec![2, 1, 1, 0]);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::count_smaller(vec![- 1, - 1]), vec![0, 0]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_smaller(vec![]), Vec::< i32 >::new());
        assert_eq!(Solution::count_smaller(vec![1]), vec![0]);
        assert_eq!(Solution::count_smaller(vec![3, 2, 1]), vec![2, 1, 0]);
        assert_eq!(Solution::count_smaller(vec![1, 2, 3]), vec![0, 0, 0]);
    }
}
