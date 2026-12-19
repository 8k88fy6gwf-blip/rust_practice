//! LeetCode 0778. Swim in Rising Water (Hard)
//!
//! Minimax Dijkstra on the grid: the cost to reach a cell is the maximum
//! elevation along the best path to it. A min-heap pops cells in increasing
//! required water level, so the first pop of the bottom-right cell is optimal.
//! Time O(n^2 log n), space O(n^2).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        if n == 0 {
            return 0;
        }
        let mut dist = vec![vec![i32::MAX; n]; n];
        let mut heap = BinaryHeap::new();
        dist[0][0] = grid[0][0];
        heap.push((Reverse(grid[0][0]), 0usize, 0usize));

        const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        while let Some((Reverse(time), r, c)) = heap.pop() {
            if time != dist[r][c] {
                continue;
            }
            if r == n - 1 && c == n - 1 {
                return time;
            }
            for &(dr, dc) in &DIRS {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nc < 0 || nr >= n as i32 || nc >= n as i32 {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                let next_time = time.max(grid[nr][nc]);
                if next_time < dist[nr][nc] {
                    dist[nr][nc] = next_time;
                    heap.push((Reverse(next_time), nr, nc));
                }
            }
        }
        dist[n - 1][n - 1]
    }
}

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
            vec![0, 1, 2, 3, 4],
            vec![24, 23, 22, 21, 5],
            vec![12, 13, 14, 15, 16],
            vec![11, 17, 18, 19, 20],
            vec![10, 9, 8, 7, 6],
        ];
        assert_eq!(Solution::swim_in_water(grid), 16);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::swim_in_water(vec![vec![5]]), 5);
        assert_eq!(Solution::swim_in_water(vec![vec![0, 1], vec![1, 0]]), 1);
        assert_eq!(
            Solution::swim_in_water(vec![vec![0, 0], vec![0, 0]]),
            0
        );
        assert_eq!(Solution::swim_in_water(Vec::new()), 0);
    }
}
