//! LeetCode 0741. Cherry Pickup (Hard)
//!
//! The forward and return trips are equivalent to two simultaneous paths from
//! `(0, 0)` to `(n-1, n-1)`. DP over the step `t = r + c` tracks both paths'
//! rows, adding a cell's cherries once when both paths share it.
//! Time O(n^3), space O(n^2).

pub struct Solution;

impl Solution {
    pub fn cherry_pickup(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        if n == 0 || grid[0][0] == -1 || grid[n - 1][n - 1] == -1 {
            return 0;
        }
        const NEG: i32 = -1_000_000_000;

        let mut prev = vec![vec![NEG; n]; n];
        prev[0][0] = grid[0][0];

        for t in 1..=(2 * n - 2) {
            let mut cur = vec![vec![NEG; n]; n];
            let lo = if t >= n { t - (n - 1) } else { 0 };
            let hi = t.min(n - 1);

            for r1 in lo..=hi {
                let c1 = t - r1;
                if grid[r1][c1] == -1 {
                    continue;
                }
                for r2 in lo..=hi {
                    let c2 = t - r2;
                    if grid[r2][c2] == -1 {
                        continue;
                    }

                    let mut best = prev[r1][r2];
                    if r1 > 0 {
                        best = best.max(prev[r1 - 1][r2]);
                    }
                    if r2 > 0 {
                        best = best.max(prev[r1][r2 - 1]);
                    }
                    if r1 > 0 && r2 > 0 {
                        best = best.max(prev[r1 - 1][r2 - 1]);
                    }
                    if best == NEG {
                        continue;
                    }

                    let gain = if r1 == r2 {
                        grid[r1][c1]
                    } else {
                        grid[r1][c1] + grid[r2][c2]
                    };
                    cur[r1][r2] = best + gain;
                }
            }
            prev = cur;
        }

        prev[n - 1][n - 1].max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let grid = vec![vec![0, 1, -1], vec![1, 0, -1], vec![1, 1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 5);
    }

    #[test]
    fn all_ones_grid() {
        let grid = vec![vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 8);

        let grid = vec![vec![1, 1], vec![1, 1]];
        assert_eq!(Solution::cherry_pickup(grid), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::cherry_pickup(vec![vec![1]]), 1);
        assert_eq!(Solution::cherry_pickup(vec![vec![0]]), 0);
        assert_eq!(
            Solution::cherry_pickup(vec![vec![1, -1], vec![-1, 1]]),
            0
        );
        assert_eq!(
            Solution::cherry_pickup(vec![vec![0, 0], vec![0, 0]]),
            0
        );
    }
}
