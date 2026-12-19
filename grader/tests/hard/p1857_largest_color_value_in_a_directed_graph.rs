#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let colors = "abaca".to_string();
        let edges = vec![vec![0, 1], vec![0, 2], vec![2, 3], vec![3, 4]];
        assert_eq!(Solution::largest_path_value(colors, edges), 3);
    }
    #[test]
    fn example_single_node() {
        assert_eq!(Solution::largest_path_value("a".to_string(), vec![]), 1);
    }
    #[test]
    fn example_cycle_returns_minus_one() {
        let colors = "ab".to_string();
        let edges = vec![vec![0, 1], vec![1, 0]];
        assert_eq!(Solution::largest_path_value(colors, edges), - 1);
    }
    #[test]
    fn longer_paths_and_disconnected_nodes() {
        let colors = "aaaca".to_string();
        let edges = vec![vec![0, 1], vec![1, 2], vec![2, 3]];
        assert_eq!(Solution::largest_path_value(colors, edges), 3);
        let colors = "aaa".to_string();
        let edges = vec![vec![0, 1], vec![1, 2]];
        assert_eq!(Solution::largest_path_value(colors, edges), 3);
    }
}
