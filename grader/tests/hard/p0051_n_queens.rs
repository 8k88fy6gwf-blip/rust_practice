#[cfg(test)]
mod tests {
    use super::*;
    fn strings(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn example_n4() {
        let expected = vec![
            strings(& [".Q..", "...Q", "Q...", "..Q."]), strings(& ["..Q.", "Q...",
            "...Q", ".Q.."]),
        ];
        let mut got = Solution::solve_n_queens(4);
        let mut exp = expected;
        got.sort();
        exp.sort();
        assert_eq!(got, exp);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::solve_n_queens(1), vec![strings(& ["Q"])]);
        assert!(Solution::solve_n_queens(2).is_empty());
        assert!(Solution::solve_n_queens(3).is_empty());
        assert_eq!(Solution::solve_n_queens(5).len(), 10);
        assert_eq!(Solution::solve_n_queens(6).len(), 4);
        assert_eq!(Solution::solve_n_queens(8).len(), 92);
    }
}
