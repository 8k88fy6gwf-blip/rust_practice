#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let grid = vec![vec![0, 2], vec![1, 3]];
        assert_eq!(Solution::swim_in_water(grid), 3);
    }
    #[test]
    fn example_2() {
        let grid = vec![
            vec![0, 1, 2, 3, 4], vec![24, 23, 22, 21, 5], vec![12, 13, 14, 15, 16],
            vec![11, 17, 18, 19, 20], vec![10, 9, 8, 7, 6],
        ];
        assert_eq!(Solution::swim_in_water(grid), 16);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::swim_in_water(vec![vec![5]]), 5);
        assert_eq!(Solution::swim_in_water(vec![vec![0, 1], vec![1, 0]]), 1);
        assert_eq!(Solution::swim_in_water(vec![vec![0, 0], vec![0, 0]]), 0);
        assert_eq!(Solution::swim_in_water(Vec::new()), 0);
    }
}
