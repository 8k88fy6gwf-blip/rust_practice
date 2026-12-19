//! LeetCode 1074. Number of Submatrices That Sum to Target (Hard)
//!
//! Fix a top and bottom row, compress columns into sums, and count subarrays
//! summing to target with a prefix-sum frequency map. Transpose when needed so
//! the squared dimension is the smaller one.
//! Time O(min(m, n)^2 * max(m, n)), space O(max(m, n)).

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn num_submatrix_sum_target(matrix: Vec<Vec<i32>>, target: i32) -> i32 {
        if matrix.is_empty() || matrix[0].is_empty() {
            return 0;
        }
        let m = matrix.len();
        let n = matrix[0].len();

        let (rows, cols, mat) = if m <= n {
            (m, n, matrix)
        } else {
            let mut transposed = vec![vec![0i32; m]; n];
            for (i, row) in matrix.iter().enumerate() {
                for (j, &value) in row.iter().enumerate() {
                    transposed[j][i] = value;
                }
            }
            (n, m, transposed)
        };

        let target = i64::from(target);
        let mut answer = 0i64;

        for top in 0..rows {
            let mut col_sums = vec![0i64; cols];
            for bottom in top..rows {
                for (col, sum) in col_sums.iter_mut().enumerate() {
                    *sum += i64::from(mat[bottom][col]);
                }

                let mut prefix = 0i64;
                let mut seen: HashMap<i64, i64> = HashMap::new();
                seen.insert(0, 1);
                for &sum in &col_sums {
                    prefix += sum;
                    if let Some(&count) = seen.get(&(prefix - target)) {
                        answer += count;
                    }
                    *seen.entry(prefix).or_insert(0) += 1;
                }
            }
        }

        answer as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(rows: &[&[i32]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::num_submatrix_sum_target(
                matrix(&[&[0, 1, 0], &[1, 1, 1], &[0, 1, 0]]),
                0
            ),
            4
        );
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(&[&[1, -1], &[-1, 1]]), 0),
            5
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(&[&[904]]), 0),
            0
        );
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(&[&[904]]), 904),
            1
        );
        assert_eq!(
            Solution::num_submatrix_sum_target(matrix(&[&[1], &[2], &[3]]), 3),
            2
        );
        assert_eq!(Solution::num_submatrix_sum_target(Vec::new(), 0), 0);
    }
}
