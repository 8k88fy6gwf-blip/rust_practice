#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let grid = vec![vec![1, 0, 0, 0], vec![1, 1, 1, 0]];
        let hits = vec![vec![1, 0]];
        assert_eq!(Solution::hit_bricks(grid, hits), vec![2]);
    }
    #[test]
    fn example_2() {
        let grid = vec![vec![1, 0, 0, 0], vec![1, 1, 0, 0]];
        let hits = vec![vec![1, 1], vec![1, 0]];
        assert_eq!(Solution::hit_bricks(grid, hits), vec![0, 0]);
    }
    #[test]
    fn top_row_and_duplicate_hits() {
        let grid = vec![vec![1, 0], vec![1, 1]];
        assert_eq!(Solution::hit_bricks(grid.clone(), vec![vec![0, 0]]), vec![2]);
        assert_eq!(Solution::hit_bricks(grid, vec![vec![0, 0], vec![0, 0]]), vec![2, 0]);
    }
    #[test]
    fn edge_cases() {
        let grid = vec![vec![1, 0], vec![0, 1]];
        assert_eq!(Solution::hit_bricks(grid.clone(), vec![vec![1, 1]]), vec![0]);
        assert_eq!(Solution::hit_bricks(grid.clone(), vec![vec![0, 1]]), vec![0]);
        assert_eq!(Solution::hit_bricks(grid, Vec::new()), Vec::< i32 >::new());
        assert_eq!(Solution::hit_bricks(vec![vec![1]], vec![vec![0, 0]]), vec![0]);
        let grid = vec![vec![1, 1], vec![1, 0]];
        assert_eq!(Solution::hit_bricks(grid, vec![vec![0, 0]]), vec![1]);
        let grid = vec![vec![1, 1], vec![1, 1]];
        assert_eq!(Solution::hit_bricks(grid, vec![vec![0, 0]]), vec![0]);
    }
}
