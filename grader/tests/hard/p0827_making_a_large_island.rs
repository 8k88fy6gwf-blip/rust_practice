#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::largest_island(vec![vec![1, 0], vec![0, 1]]), 3);
        assert_eq!(Solution::largest_island(vec![vec![1, 1], vec![1, 1]]), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::largest_island(vec![vec![0]]), 1);
        assert_eq!(Solution::largest_island(vec![vec![1]]), 1);
        assert_eq!(Solution::largest_island(vec![vec![0, 0], vec![0, 0]]), 1);
        assert_eq!(
            Solution::largest_island(vec![vec![1, 0, 1], vec![1, 0, 1], vec![1, 0, 1]]),
            7
        );
        assert_eq!(Solution::largest_island(vec![]), 0);
    }
}
