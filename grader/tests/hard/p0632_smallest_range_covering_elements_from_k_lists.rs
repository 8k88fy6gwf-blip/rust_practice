#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let nums = vec![
            vec![4, 10, 15, 24, 26], vec![0, 9, 12, 20], vec![5, 18, 22, 30],
        ];
        assert_eq!(Solution::smallest_range(nums), vec![20, 24]);
        let nums = vec![vec![1, 2, 3], vec![1, 2, 3], vec![1, 2, 3]];
        assert_eq!(Solution::smallest_range(nums), vec![1, 1]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::smallest_range(vec![vec![1, 5, 9]]), vec![1, 1]);
        assert_eq!(
            Solution::smallest_range(vec![vec![5], vec![5], vec![5]]), vec![5, 5]
        );
        assert_eq!(
            Solution::smallest_range(vec![vec![- 10, 0], vec![- 5, 3]]), vec![0, 3]
        );
    }
}
