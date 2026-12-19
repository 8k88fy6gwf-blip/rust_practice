//! LeetCode 51. N-Queens (Hard)
//!
//! Backtracking row by row, tracking used columns and both diagonals with
//! boolean arrays; build the board strings when a full placement is found.
//! Time: O(n! * n), Space: O(n) recursion (plus the output).

pub struct Solution;

impl Solution {
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        if n <= 0 {
            return Vec::new();
        }
        let n = n as usize;
        let mut result = Vec::new();
        let mut cols = vec![false; n];
        let mut diag_down = vec![false; 2 * n - 1]; // r - c + n - 1
        let mut diag_up = vec![false; 2 * n - 1]; // r + c
        let mut rows = vec![0usize; n];

        fn backtrack(
            row: usize,
            n: usize,
            cols: &mut [bool],
            diag_down: &mut [bool],
            diag_up: &mut [bool],
            rows: &mut [usize],
            result: &mut Vec<Vec<String>>,
        ) {
            if row == n {
                let board = rows
                    .iter()
                    .map(|&c| {
                        let mut chars = vec![b'.'; n];
                        chars[c] = b'Q';
                        String::from_utf8(chars).unwrap()
                    })
                    .collect();
                result.push(board);
                return;
            }
            for col in 0..n {
                let d1 = row + n - 1 - col;
                let d2 = row + col;
                if !cols[col] && !diag_down[d1] && !diag_up[d2] {
                    cols[col] = true;
                    diag_down[d1] = true;
                    diag_up[d2] = true;
                    rows[row] = col;
                    backtrack(row + 1, n, cols, diag_down, diag_up, rows, result);
                    cols[col] = false;
                    diag_down[d1] = false;
                    diag_up[d2] = false;
                }
            }
        }

        backtrack(
            0,
            n,
            &mut cols,
            &mut diag_down,
            &mut diag_up,
            &mut rows,
            &mut result,
        );
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn example_n4() {
        let expected = vec![
            strings(&[".Q..", "...Q", "Q...", "..Q."]),
            strings(&["..Q.", "Q...", "...Q", ".Q.."]),
        ];
        let mut got = Solution::solve_n_queens(4);
        let mut exp = expected;
        got.sort();
        exp.sort();
        assert_eq!(got, exp);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::solve_n_queens(1), vec![strings(&["Q"])]);
        assert!(Solution::solve_n_queens(2).is_empty());
        assert!(Solution::solve_n_queens(3).is_empty());
        assert_eq!(Solution::solve_n_queens(5).len(), 10);
        assert_eq!(Solution::solve_n_queens(6).len(), 4);
        assert_eq!(Solution::solve_n_queens(8).len(), 92);
    }
}
