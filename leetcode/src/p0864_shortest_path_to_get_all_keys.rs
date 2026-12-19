//! LeetCode 864. Shortest Path to Get All Keys (Hard)
//!
//! BFS over states `(row, column, collected-key-mask)`. There are at most
//! `30 * 30 * 2^6` states; locks are passable only when their key bit is set.
//! Time: O(m * n * 64). Space: O(m * n * 64).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn shortest_path_all_keys(grid: Vec<String>) -> i32 {
        let rows = grid.len();
        if rows == 0 {
            return -1;
        }
        let cols = grid[0].len();
        if cols == 0 {
            return -1;
        }

        let cells: Vec<Vec<u8>> = grid.iter().map(|row| row.as_bytes().to_vec()).collect();
        let mut start = (0usize, 0usize);
        let mut all_keys = 0usize;

        for (r, row) in cells.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                if ch == b'@' {
                    start = (r, c);
                } else if (b'a'..=b'f').contains(&ch) {
                    all_keys |= 1usize << (ch - b'a');
                }
            }
        }

        let mask_count = 64usize;
        let state_index = |r: usize, c: usize, mask: usize| -> usize {
            (r * cols + c) * mask_count + mask
        };

        let mut dist = vec![-1i32; rows * cols * mask_count];
        let start_index = state_index(start.0, start.1, 0);
        dist[start_index] = 0;

        let mut queue = VecDeque::new();
        queue.push_back((start.0, start.1, 0usize));

        let directions = [(-1i32, 0), (1, 0), (0, -1), (0, 1)];

        while let Some((r, c, mask)) = queue.pop_front() {
            let d = dist[state_index(r, c, mask)];
            if mask == all_keys {
                return d;
            }

            for &(dr, dc) in &directions {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                let ch = cells[nr][nc];

                if ch == b'#' {
                    continue;
                }

                let mut next_mask = mask;
                if (b'a'..=b'f').contains(&ch) {
                    next_mask |= 1usize << (ch - b'a');
                } else if (b'A'..=b'F').contains(&ch) {
                    let bit = 1usize << (ch - b'A');
                    if mask & bit == 0 {
                        continue;
                    }
                }

                let next_index = state_index(nr, nc, next_mask);
                if dist[next_index] == -1 {
                    dist[next_index] = d + 1;
                    queue.push_back((nr, nc, next_mask));
                }
            }
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|row| row.to_string()).collect()
    }

    #[test]
    fn examples() {
        assert_eq!(
            Solution::shortest_path_all_keys(grid(&["@.a..", "###.#", "b.A.B"])),
            8
        );
        assert_eq!(
            Solution::shortest_path_all_keys(grid(&["@..aA", "..B#.", "....b"])),
            6
        );
        assert_eq!(Solution::shortest_path_all_keys(grid(&["@Aa"])), -1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::shortest_path_all_keys(grid(&["@"])), 0);
        assert_eq!(Solution::shortest_path_all_keys(grid(&["@a"])), 1);
        assert_eq!(
            Solution::shortest_path_all_keys(grid(&["@#a"])),
            -1
        );
        assert_eq!(
            Solution::shortest_path_all_keys(grid(&["@AB", "ab."])),
            2
        );
        assert_eq!(
            Solution::shortest_path_all_keys(grid(&["@A.a"])),
            -1
        );
        assert_eq!(Solution::shortest_path_all_keys(vec![]), -1);
    }
}
