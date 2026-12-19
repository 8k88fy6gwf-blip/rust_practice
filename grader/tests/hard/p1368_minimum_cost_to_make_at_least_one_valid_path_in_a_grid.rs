#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_zero_cost_path() {
        let grid = vec![vec![1, 1, 3], vec![3, 2, 2], vec![1, 1, 4]];
        assert_eq!(Solution::min_cost(grid), 0);
    }
    #[test]
    fn example_needs_one_change() {
        let grid = vec![vec![1, 2], vec![4, 3]];
        assert_eq!(Solution::min_cost(grid), 1);
    }
    #[test]
    fn all_left_grid() {
        let grid = vec![vec![2, 2], vec![2, 2]];
        assert_eq!(Solution::min_cost(grid), 2);
    }
    #[test]
    fn alternating_rows_grid() {
        let grid = vec![
            vec![1, 1, 1, 1], vec![2, 2, 2, 2], vec![1, 1, 1, 1], vec![2, 2, 2, 2],
        ];
        assert_eq!(Solution::min_cost(grid), 3);
    }
    #[test]
    fn edge_single_cell() {
        assert_eq!(Solution::min_cost(vec![vec![3]]), 0);
    }
}
