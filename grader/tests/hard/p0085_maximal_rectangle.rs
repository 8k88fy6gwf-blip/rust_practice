#[cfg(test)]
mod tests {
    use super::*;
    fn matrix(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }
    #[test]
    fn example_1() {
        let input = matrix(&["10100", "10111", "11111", "10010"]);
        assert_eq!(Solution::maximal_rectangle(input), 6);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::maximal_rectangle(matrix(& ["0"])), 0);
    }
    #[test]
    fn example_3() {
        assert_eq!(Solution::maximal_rectangle(matrix(& ["1"])), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::maximal_rectangle(Vec::new()), 0);
        assert_eq!(Solution::maximal_rectangle(matrix(& ["000", "000"])), 0);
        assert_eq!(Solution::maximal_rectangle(matrix(& ["11", "11"])), 4);
        assert_eq!(Solution::maximal_rectangle(matrix(& ["1111", "1111", "1111"])), 12);
        assert_eq!(Solution::maximal_rectangle(matrix(& ["10", "01", "10", "01"])), 1);
        assert_eq!(
            Solution::maximal_rectangle(matrix(& ["10", "10", "00", "01", "01"])), 2
        );
    }
}
