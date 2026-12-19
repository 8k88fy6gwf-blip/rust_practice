#[cfg(test)]
mod tests {
    use super::*;
    fn graph(rows: &[&[i32]]) -> Vec<Vec<i32>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }
    #[test]
    fn leetcode_examples() {
        assert_eq!(
            Solution::cat_mouse_game(graph(& [& [2, 5], & [3], & [0, 4, 5], & [1, 4, 5],
            & [2, 3], & [0, 2, 3],])), 0
        );
        assert_eq!(
            Solution::cat_mouse_game(graph(& [& [1, 3], & [0], & [3], & [0, 2]])), 1
        );
    }
    #[test]
    fn mouse_escapes_immediately() {
        assert_eq!(Solution::cat_mouse_game(graph(& [& [1], & [0, 2], & [1]])), 1);
    }
    #[test]
    fn cat_wins_when_mouse_has_no_escape() {
        assert_eq!(Solution::cat_mouse_game(graph(& [& [2], & [2], & [0, 1]])), 2);
    }
}
