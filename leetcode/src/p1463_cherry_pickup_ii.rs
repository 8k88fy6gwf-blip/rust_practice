//! LeetCode 1463. Cherry Pickup II (Hard)
//!
//! Row-by-row DP over the two robots' column positions; both robots move
//! down-left, down, or down-right, and cherries are counted once if they meet.
//! Time: O(rows * cols^2 * 9). Space: O(cols^2).

pub struct Solution;

impl Solution {
    pub fn cherry_pickup(grid: Vec<Vec<i32>>) -> i32 {
        let rows = grid.len();
        let cols = grid[0].len();
        const NEG: i32 = -1_000_000_000;

        let mut dp = vec![vec![NEG; cols]; cols];
        let mut initial = grid[0][0];
        if cols > 1 {
            initial += grid[0][cols - 1];
        }
        dp[0][cols - 1] = initial;

        for r in 1..rows {
            let mut next = vec![vec![NEG; cols]; cols];
            for c1 in 0..cols {
                for c2 in 0..cols {
                    let prev = dp[c1][c2];
                    if prev == NEG {
                        continue;
                    }
                    for d1 in -1i32..=1 {
                        let nc1 = c1 as i32 + d1;
                        if nc1 < 0 || nc1 >= cols as i32 {
                            continue;
                        }
                        let nc1 = nc1 as usize;
                        for d2 in -1i32..=1 {
                            let nc2 = c2 as i32 + d2;
                            if nc2 < 0 || nc2 >= cols as i32 {
                                continue;
                            }
                            let nc2 = nc2 as usize;
                            let mut gain = grid[r][nc1];
                            if nc2 != nc1 {
                                gain += grid[r][nc2];
                            }
                            let cand = prev + gain;
                            if cand > next[nc1][nc2] {
                                next[nc1][nc2] = cand;
                            }
                        }
                    }
                }
            }
            dp = next;
        }

        dp.iter()
            .flatten()
            .copied()
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let grid = vec![
            vec![3, 1, 1],
            vec![2, 5, 1],
            vec![1, 5, 5],
            vec![2, 1, 1],
        ];
        assert_eq!(Solution::cherry_pickup(grid), 24);
    }

    #[test]
    fn example_2() {
        let grid = vec![
            vec![1, 0, 0, 0, 0, 0, 1],
            vec![2, 0, 0, 0, 0, 3, 0],
            vec![2, 0, 9, 0, 0, 0, 0],
            vec![0, 3, 0, 5, 4, 0, 0],
            vec![1, 0, 2, 3, 0, 0, 6],
        ];
        assert_eq!(Solution::cherry_pickup(grid), 28);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::cherry_pickup(vec![vec![5]]), 5);
        assert_eq!(Solution::cherry_pickup(vec![vec![1], vec![2], vec![3]]), 6);
        // One row: robots start in the two corner cells.
        assert_eq!(Solution::cherry_pickup(vec![vec![1, 2, 3]]), 4);
    }
}
