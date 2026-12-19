#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::trap(vec![]), 0);
        assert_eq!(Solution::trap(vec![5]), 0);
        assert_eq!(Solution::trap(vec![1, 2]), 0);
        assert_eq!(Solution::trap(vec![1, 2, 3, 4]), 0);
        assert_eq!(Solution::trap(vec![4, 3, 2, 1]), 0);
        assert_eq!(Solution::trap(vec![3, 0, 0, 0, 3]), 9);
    }
}
