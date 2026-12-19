//! LeetCode 329. Longest Increasing Path in a Matrix (Hard)
//!
//! Treat strictly increasing adjacent moves as a DAG and run Kahn's algorithm
//! layer by layer; the number of layers equals the longest increasing path.
//! Avoids recursion depth issues on large grids.
//! Time O(m * n), space O(m * n).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn longest_increasing_path(matrix: Vec<Vec<i32>>) -> i32 {
        let m = matrix.len();
        if m == 0 {
            return 0;
        }
        let n = matrix[0].len();
        if n == 0 {
            return 0;
        }

        const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut indegree = vec![vec![0u32; n]; m];

        for r in 0..m {
            for c in 0..n {
                for &(dr, dc) in &DIRS {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < m as isize && nc >= 0 && nc < n as isize {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if matrix[nr][nc] > matrix[r][c] {
                            indegree[nr][nc] += 1;
                        }
                    }
                }
            }
        }

        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        for r in 0..m {
            for c in 0..n {
                if indegree[r][c] == 0 {
                    queue.push_back((r, c));
                }
            }
        }

        let mut layers = 0i32;
        while !queue.is_empty() {
            layers += 1;
            for _ in 0..queue.len() {
                let (r, c) = queue.pop_front().unwrap();
                for &(dr, dc) in &DIRS {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < m as isize && nc >= 0 && nc < n as isize {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if matrix[nr][nc] > matrix[r][c] {
                            indegree[nr][nc] -= 1;
                            if indegree[nr][nc] == 0 {
                                queue.push_back((nr, nc));
                            }
                        }
                    }
                }
            }
        }

        layers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let matrix = vec![vec![9, 9, 4], vec![6, 6, 8], vec![2, 1, 1]];
        assert_eq!(Solution::longest_increasing_path(matrix), 4);
    }

    #[test]
    fn example_2() {
        let matrix = vec![vec![3, 4, 5], vec![3, 2, 6], vec![2, 2, 1]];
        assert_eq!(Solution::longest_increasing_path(matrix), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::longest_increasing_path(vec![]), 0);
        assert_eq!(Solution::longest_increasing_path(vec![vec![]]), 0);
        assert_eq!(Solution::longest_increasing_path(vec![vec![5]]), 1);
        assert_eq!(
            Solution::longest_increasing_path(vec![vec![1, 1], vec![1, 1]]),
            1
        );
        assert_eq!(
            Solution::longest_increasing_path(vec![vec![1, 2], vec![4, 3]]),
            4
        );
    }
}
