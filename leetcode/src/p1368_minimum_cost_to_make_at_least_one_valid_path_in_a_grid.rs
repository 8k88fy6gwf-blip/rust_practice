//! LeetCode 1368. Minimum Cost to Make at Least One Valid Path in a Grid (Hard)
//!
//! 0-1 BFS on the grid: moving in a cell's indicated direction costs 0, while
//! moving in any other direction changes that cell's sign and costs 1.
//! Time: O(rows * cols). Space: O(rows * cols).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn min_cost(grid: Vec<Vec<i32>>) -> i32 {
        let rows = grid.len();
        let cols = grid[0].len();
        let mut dist = vec![vec![i32::MAX; cols]; rows];
        dist[0][0] = 0;

        // Directions correspond to signs 1, 2, 3, 4: right, left, down, up.
        const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

        let mut deque = VecDeque::new();
        deque.push_front((0usize, 0usize, 0i32));

        while let Some((r, c, d)) = deque.pop_front() {
            if d != dist[r][c] {
                continue;
            }
            for (k, &(dr, dc)) in DIRS.iter().enumerate() {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                let cost = if grid[r][c] == k as i32 + 1 { 0 } else { 1 };
                let nd = d + cost;
                if nd < dist[nr][nc] {
                    dist[nr][nc] = nd;
                    if cost == 0 {
                        deque.push_front((nr, nc, nd));
                    } else {
                        deque.push_back((nr, nc, nd));
                    }
                }
            }
        }

        dist[rows - 1][cols - 1]
    }
}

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
            vec![1, 1, 1, 1],
            vec![2, 2, 2, 2],
            vec![1, 1, 1, 1],
            vec![2, 2, 2, 2],
        ];
        assert_eq!(Solution::min_cost(grid), 3);
    }

    #[test]
    fn edge_single_cell() {
        assert_eq!(Solution::min_cost(vec![vec![3]]), 0);
    }
}
