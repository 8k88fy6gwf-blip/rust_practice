#[cfg(test)]
mod tests {
    use super::*;
    fn points(coords: &[[i32; 2]]) -> Vec<Vec<i32>> {
        coords.iter().map(|p| vec![p[0], p[1]]).collect()
    }
    #[test]
    fn example_1() {
        assert_eq!(Solution::max_points(points(& [[1, 1], [2, 2], [3, 3]])), 3);
    }
    #[test]
    fn example_2() {
        assert_eq!(
            Solution::max_points(points(& [[1, 1], [3, 2], [5, 3], [4, 1], [2, 3], [1,
            4],])), 4
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_points(Vec::new()), 0);
        assert_eq!(Solution::max_points(points(& [[0, 0]])), 1);
        assert_eq!(Solution::max_points(points(& [[0, 0], [1, 1]])), 2);
        assert_eq!(Solution::max_points(points(& [[0, 0], [0, 0], [0, 0]])), 3);
        assert_eq!(Solution::max_points(points(& [[1, 1], [1, 1], [2, 2], [2, 2]])), 4);
        assert_eq!(Solution::max_points(points(& [[0, 0], [0, 5], [0, 10], [1, 1]])), 3);
        assert_eq!(Solution::max_points(points(& [[0, 0], [1, 1], [1, 2], [2, 2]])), 3);
    }
}
