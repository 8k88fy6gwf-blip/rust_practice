#[cfg(test)]
mod tests {
    use super::*;
    fn edges(items: &[&[i32]]) -> Vec<Vec<i32>> {
        items.iter().map(|edge| edge.to_vec()).collect()
    }
    fn canonical(mut result: Vec<Vec<i32>>) -> Vec<(i32, i32)> {
        for edge in &mut result {
            if edge[0] > edge[1] {
                edge.swap(0, 1);
            }
        }
        let mut pairs: Vec<(i32, i32)> = result
            .into_iter()
            .map(|e| (e[0], e[1]))
            .collect();
        pairs.sort_unstable();
        pairs
    }
    #[test]
    fn leetcode_examples() {
        assert_eq!(
            canonical(Solution::critical_connections(4, edges(& [& [0, 1], & [1, 2], &
            [2, 0], & [1, 3]]))), vec![(1, 3)]
        );
        assert_eq!(
            canonical(Solution::critical_connections(2, edges(& [& [0, 1]]))), vec![(0,
            1)]
        );
    }
    #[test]
    fn cycles_chains_and_parallel_edges() {
        assert!(
            Solution::critical_connections(3, edges(& [& [0, 1], & [1, 2], & [2, 0]]))
            .is_empty()
        );
        assert_eq!(
            canonical(Solution::critical_connections(5, edges(& [& [0, 1], & [1, 2], &
            [2, 3], & [3, 4]]))), vec![(0, 1), (1, 2), (2, 3), (3, 4)]
        );
        assert!(
            Solution::critical_connections(2, edges(& [& [0, 1], & [0, 1]])).is_empty()
        );
        assert!(Solution::critical_connections(1, Vec::new()).is_empty());
    }
}
