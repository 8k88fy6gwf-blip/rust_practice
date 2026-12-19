//! LeetCode 37. Sudoku Solver (Hard)
//!
//! Backtracking over the empty cells using bitmasks for the digits already
//! present in each row, column, and 3x3 box. Each cell tries digits 1-9.
//! Time: O(9^(empty cells)) worst case, Space: O(empty cells).

pub struct Solution;

impl Solution {
    pub fn solve_sudoku(board: &mut Vec<Vec<char>>) {
        let mut row_masks = [0u16; 9];
        let mut col_masks = [0u16; 9];
        let mut box_masks = [0u16; 9];
        let mut empties: Vec<(usize, usize)> = Vec::new();

        for r in 0..9 {
            for c in 0..9 {
                let ch = board[r][c];
                if ch == '.' {
                    empties.push((r, c));
                } else if ('1'..='9').contains(&ch) {
                    let bit = 1u16 << (ch as u8 - b'1');
                    row_masks[r] |= bit;
                    col_masks[c] |= bit;
                    box_masks[(r / 3) * 3 + c / 3] |= bit;
                }
            }
        }

        fn solve(
            board: &mut [Vec<char>],
            empties: &[(usize, usize)],
            idx: usize,
            row: &mut [u16; 9],
            col: &mut [u16; 9],
            bx: &mut [u16; 9],
        ) -> bool {
            if idx == empties.len() {
                return true;
            }
            let (r, c) = empties[idx];
            let b = (r / 3) * 3 + c / 3;
            let used = row[r] | col[c] | bx[b];

            for d in 0..9u16 {
                let bit = 1u16 << d;
                if used & bit == 0 {
                    board[r][c] = (b'1' + d as u8) as char;
                    row[r] |= bit;
                    col[c] |= bit;
                    bx[b] |= bit;
                    if solve(board, empties, idx + 1, row, col, bx) {
                        return true;
                    }
                    row[r] ^= bit;
                    col[c] ^= bit;
                    bx[b] ^= bit;
                }
            }

            board[r][c] = '.';
            false
        }

        solve(
            board,
            &empties,
            0,
            &mut row_masks,
            &mut col_masks,
            &mut box_masks,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_from(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|s| s.chars().collect()).collect()
    }

    #[test]
    fn example() {
        let mut board = board_from(&[
            "53..7....",
            "6..195...",
            ".98....6.",
            "8...6...3",
            "4..8.3..1",
            "7...2...6",
            ".6....28.",
            "...419..5",
            "....8..79",
        ]);
        Solution::solve_sudoku(&mut board);
        let expected = board_from(&[
            "534678912",
            "672195348",
            "198342567",
            "859761423",
            "426853791",
            "713924856",
            "961537284",
            "287419635",
            "345286179",
        ]);
        assert_eq!(board, expected);
    }

    #[test]
    fn nearly_complete_and_empty() {
        let mut board = board_from(&[
            "534678912",
            "672195348",
            "198342567",
            "859761423",
            "426853791",
            "713924856",
            "961537284",
            "287419635",
            "34528617.",
        ]);
        Solution::solve_sudoku(&mut board);
        assert_eq!(board[8][8], '9');

        let mut empty = vec![vec!['.'; 9]; 9];
        Solution::solve_sudoku(&mut empty);
        // Every row, column and box contains digits 1..=9 exactly once.
        for i in 0..9 {
            let mut row: Vec<char> = empty[i].clone();
            row.sort_unstable();
            assert_eq!(row, "123456789".chars().collect::<Vec<_>>());
            let mut col: Vec<char> = (0..9).map(|r| empty[r][i]).collect();
            col.sort_unstable();
            assert_eq!(col, "123456789".chars().collect::<Vec<_>>());
        }
        for br in 0..3 {
            for bc in 0..3 {
                let mut bx: Vec<char> = Vec::new();
                for r in 0..3 {
                    for c in 0..3 {
                        bx.push(empty[br * 3 + r][bc * 3 + c]);
                    }
                }
                bx.sort_unstable();
                assert_eq!(bx, "123456789".chars().collect::<Vec<_>>());
            }
        }
    }
}
