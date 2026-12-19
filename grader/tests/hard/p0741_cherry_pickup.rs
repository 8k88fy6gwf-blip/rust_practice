#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let grid = vec![vec![0, 1, - 1], vec![1, 0, - 1], vec![1, 1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 5);
    }
    #[test]
    fn all_ones_grid() {
        let grid = vec![vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 8);
        let grid = vec![vec![1, 1], vec![1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::cherry_pickup(vec![vec![1]]), 1);
        assert_eq!(Solution::cherry_pickup(vec![vec![0]]), 0);
        assert_eq!(Solution::cherry_pickup(vec![vec![1, - 1], vec![- 1, 1]]), 0);
        assert_eq!(Solution::cherry_pickup(vec![vec![0, 0], vec![0, 0]]), 0);
    }
}
