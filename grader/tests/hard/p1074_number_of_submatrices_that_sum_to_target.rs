#[cfg(test)]
mod tests {
    use super::*;
    fn matrix(rows: &[&[i32]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }
    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(& [& [0, 1, 0], & [1, 1, 1], & [0,
            1, 0]]), 0), 4
        );
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(& [& [1, - 1], & [- 1, 1]]), 0), 5
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::num_submatrix_sum_target(matrix(& [& [904]]), 0), 0);
        assert_eq!(Solution::num_submatrix_sum_target(matrix(& [& [904]]), 904), 1);
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(& [& [1], & [2], & [3]]), 3), 2
        );
        assert_eq!(Solution::num_submatrix_sum_target(Vec::new(), 0), 0);
    }
}
