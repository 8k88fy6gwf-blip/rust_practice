#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let edges = vec![vec![1, 2], vec![1, 3], vec![2, 3]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![2, 3]);
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![4, 1], vec![1, 5]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![4, 1]);
    }
    #[test]
    fn edge_cases() {
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 1], vec![4, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![3, 1]);
        let edges = vec![vec![1, 2], vec![2, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![2, 1]);
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![3, 1]);
    }
}
