#[cfg(test)]
mod tests {
    use super::*;
    fn sorted(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        v.sort();
        v
    }
    #[test]
    fn examples() {
        let trees = vec![
            vec![1, 1], vec![2, 2], vec![2, 0], vec![1, 0], vec![2, 1], vec![1, 2],
        ];
        let expected = vec![
            vec![1, 0], vec![1, 1], vec![1, 2], vec![2, 0], vec![2, 1], vec![2, 2],
        ];
        assert_eq!(sorted(Solution::outer_trees(trees)), sorted(expected));
        let collinear = vec![vec![1, 2], vec![2, 2], vec![4, 2]];
        let expected_collinear = vec![vec![1, 2], vec![2, 2], vec![4, 2]];
        assert_eq!(sorted(Solution::outer_trees(collinear)), sorted(expected_collinear));
    }
    #[test]
    fn edge_cases() {
        let trees = vec![vec![0, 0], vec![0, 4], vec![4, 0], vec![4, 4], vec![2, 2]];
        let expected = vec![vec![0, 0], vec![0, 4], vec![4, 0], vec![4, 4]];
        assert_eq!(sorted(Solution::outer_trees(trees)), sorted(expected));
        assert_eq!(Solution::outer_trees(vec![vec![5, 5]]), vec![vec![5, 5]]);
        assert_eq!(
            sorted(Solution::outer_trees(vec![vec![1, 1], vec![2, 2]])), vec![vec![1, 1],
            vec![2, 2]]
        );
        let dup = vec![vec![0, 0], vec![0, 0], vec![2, 0], vec![0, 2]];
        let expected_dup = vec![vec![0, 0], vec![0, 2], vec![2, 0]];
        assert_eq!(sorted(Solution::outer_trees(dup)), sorted(expected_dup));
    }
}
