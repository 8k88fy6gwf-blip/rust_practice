#[cfg(test)]
mod tests {
    use super::*;
    fn board_from(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|s| s.chars().collect()).collect()
    }
    #[test]
    fn example() {
        let mut board = board_from(
            &[
                "53..7....",
                "6..195...",
                ".98....6.",
                "8...6...3",
                "4..8.3..1",
                "7...2...6",
                ".6....28.",
                "...419..5",
                "....8..79",
            ],
        );
        Solution::solve_sudoku(&mut board);
        let expected = board_from(
            &[
                "534678912",
                "672195348",
                "198342567",
                "859761423",
                "426853791",
                "713924856",
                "961537284",
                "287419635",
                "345286179",
            ],
        );
        assert_eq!(board, expected);
    }
    #[test]
    fn nearly_complete_and_empty() {
        let mut board = board_from(
            &[
                "534678912",
                "672195348",
                "198342567",
                "859761423",
                "426853791",
                "713924856",
                "961537284",
                "287419635",
                "34528617.",
            ],
        );
        Solution::solve_sudoku(&mut board);
        assert_eq!(board[8] [8], '9');
        let mut empty = vec![vec!['.'; 9]; 9];
        Solution::solve_sudoku(&mut empty);
        for i in 0..9 {
            let mut row: Vec<char> = empty[i].clone();
            row.sort_unstable();
            assert_eq!(row, "123456789".chars().collect::< Vec < _ >> ());
            let mut col: Vec<char> = (0..9).map(|r| empty[r][i]).collect();
            col.sort_unstable();
            assert_eq!(col, "123456789".chars().collect::< Vec < _ >> ());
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
                assert_eq!(bx, "123456789".chars().collect::< Vec < _ >> ());
            }
        }
    }
}
