#[cfg(test)]
mod tests {
    use super::*;
    fn grid(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|row| row.to_string()).collect()
    }
    #[test]
    fn examples() {
        assert_eq!(
            Solution::shortest_path_all_keys(grid(& ["@.a..", "###.#", "b.A.B"])), 8
        );
        assert_eq!(
            Solution::shortest_path_all_keys(grid(& ["@..aA", "..B#.", "....b"])), 6
        );
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@Aa"])), - 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@"])), 0);
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@a"])), 1);
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@#a"])), - 1);
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@AB", "ab."])), 2);
        assert_eq!(Solution::shortest_path_all_keys(grid(& ["@A.a"])), - 1);
        assert_eq!(Solution::shortest_path_all_keys(vec![]), - 1);
    }
}
