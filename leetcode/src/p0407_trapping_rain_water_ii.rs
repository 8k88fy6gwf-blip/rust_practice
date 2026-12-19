//! LeetCode 407. Trapping Rain Water II (Hard)
//!
//! Flood the terrain inward from the boundary using a min-heap.  The heap's
//! current level is the lowest possible escape height for newly reached cells,
//! so every lower cell traps exactly `level - height` water.
//!
//! Time: O(m * n * log(m * n)).  Space: O(m * n).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn trap_rain_water(height_map: Vec<Vec<i32>>) -> i32 {
        let rows = height_map.len();
        if rows == 0 {
            return 0;
        }
        let cols = height_map[0].len();
        if cols == 0 {
            return 0;
        }

        let mut visited = vec![vec![false; cols]; rows];
        let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();

        for r in 0..rows {
            for c in 0..cols {
                if r == 0 || r == rows - 1 || c == 0 || c == cols - 1 {
                    visited[r][c] = true;
                    heap.push(Reverse((height_map[r][c], r, c)));
                }
            }
        }

        let mut water: i64 = 0;
        const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        while let Some(Reverse((level, r, c))) = heap.pop() {
            for &(dr, dc) in &DIRS {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                if visited[nr][nc] {
                    continue;
                }
                visited[nr][nc] = true;

                let h = height_map[nr][nc];
                if h < level {
                    water += (level - h) as i64;
                }
                heap.push(Reverse((level.max(h), nr, nc)));
            }
        }

        water as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        let map1 = vec![
            vec![1, 4, 3, 1, 3, 2],
            vec![3, 2, 1, 3, 2, 4],
            vec![2, 3, 3, 2, 3, 1],
        ];
        assert_eq!(Solution::trap_rain_water(map1), 4);

        let map2 = vec![
            vec![3, 3, 3, 3, 3],
            vec![3, 2, 2, 2, 3],
            vec![3, 2, 1, 2, 3],
            vec![3, 2, 2, 2, 3],
            vec![3, 3, 3, 3, 3],
        ];
        assert_eq!(Solution::trap_rain_water(map2), 10);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::trap_rain_water(vec![vec![1, 1], vec![1, 1]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![vec![5]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![vec![1, 2, 3]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![]), 0);
        assert_eq!(
            Solution::trap_rain_water(vec![
                vec![5, 5, 5, 5],
                vec![5, 0, 0, 5],
                vec![5, 5, 5, 5],
            ]),
            10
        );
        assert_eq!(
            Solution::trap_rain_water(vec![
                vec![5, 5, 5, 5, 5],
                vec![5, 0, 0, 0, 5],
                vec![5, 5, 5, 5, 5],
            ]),
            15
        );
        assert_eq!(
            Solution::trap_rain_water(vec![
                vec![5, 5, 5, 5, 5],
                vec![5, 0, 1, 0, 5],
                vec![5, 5, 5, 5, 5],
            ]),
            14
        );
    }
}
