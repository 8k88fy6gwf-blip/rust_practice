//! LeetCode 827. Making A Large Island (Hard)
//!
//! Label every 4-connected component of 1s, recording its size. Flipping a
//! single 0 then joins it to the distinct components among its four neighbors.
//! Time: O(n^2). Space: O(n^2).

pub struct Solution;

impl Solution {
    pub fn largest_island(grid: Vec<Vec<i32>>) -> i32 {
        let rows = grid.len();
        if rows == 0 {
            return 0;
        }
        let cols = grid[0].len();
        if cols == 0 {
            return 0;
        }

        let mut label = vec![vec![0i32; cols]; rows];
        let mut sizes = vec![0usize]; // sizes[0] is unused.
        let mut best = 0usize;
        let directions = [(-1i32, 0), (1, 0), (0, -1), (0, 1)];

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != 1 || label[r][c] != 0 {
                    continue;
                }

                let id = sizes.len() as i32;
                let mut size = 0usize;
                let mut stack = vec![(r, c)];
                label[r][c] = id;

                while let Some((x, y)) = stack.pop() {
                    size += 1;
                    for &(dx, dy) in &directions {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= rows as i32 || ny >= cols as i32 {
                            continue;
                        }
                        let nx = nx as usize;
                        let ny = ny as usize;
                        if grid[nx][ny] == 1 && label[nx][ny] == 0 {
                            label[nx][ny] = id;
                            stack.push((nx, ny));
                        }
                    }
                }

                sizes.push(size);
                best = best.max(size);
            }
        }

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != 0 {
                    continue;
                }

                let mut neighbor_ids = [0i32; 4];
                let mut count = 0usize;
                for &(dx, dy) in &directions {
                    let nx = r as i32 + dx;
                    let ny = c as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= rows as i32 || ny >= cols as i32 {
                        continue;
                    }
                    let id = label[nx as usize][ny as usize];
                    if id != 0 && !neighbor_ids[..count].contains(&id) {
                        neighbor_ids[count] = id;
                        count += 1;
                    }
                }

                let mut total = 1usize;
                for &id in &neighbor_ids[..count] {
                    total += sizes[id as usize];
                }
                best = best.max(total);
            }
        }

        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::largest_island(vec![vec![1, 0], vec![0, 1]]),
            3
        );
        assert_eq!(
            Solution::largest_island(vec![vec![1, 1], vec![1, 1]]),
            4
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::largest_island(vec![vec![0]]), 1);
        assert_eq!(Solution::largest_island(vec![vec![1]]), 1);
        assert_eq!(
            Solution::largest_island(vec![vec![0, 0], vec![0, 0]]),
            1
        );
        assert_eq!(
            Solution::largest_island(vec![
                vec![1, 0, 1],
                vec![1, 0, 1],
                vec![1, 0, 1]
            ]),
            7
        );
        assert_eq!(Solution::largest_island(vec![]), 0);
    }
}
