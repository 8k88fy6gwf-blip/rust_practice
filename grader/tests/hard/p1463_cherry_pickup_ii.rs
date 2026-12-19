#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let grid = vec![vec![3, 1, 1], vec![2, 5, 1], vec![1, 5, 5], vec![2, 1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 24);
    }
    #[test]
    fn example_2() {
        let grid = vec![
            vec![1, 0, 0, 0, 0, 0, 1], vec![2, 0, 0, 0, 0, 3, 0], vec![2, 0, 9, 0, 0, 0,
            0], vec![0, 3, 0, 5, 4, 0, 0], vec![1, 0, 2, 3, 0, 0, 6],
        ];
        assert_eq!(Solution::cherry_pickup(grid), 28);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::cherry_pickup(vec![vec![5]]), 5);
        assert_eq!(Solution::cherry_pickup(vec![vec![1], vec![2], vec![3]]), 6);
        assert_eq!(Solution::cherry_pickup(vec![vec![1, 2, 3]]), 4);
    }
}
