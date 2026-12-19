#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_path() {
        assert_eq!(Solution::magnificent_sets(3, vec![vec![1, 2], vec![2, 3]]), 3);
    }
    #[test]
    fn example_cycle() {
        assert_eq!(
            Solution::magnificent_sets(3, vec![vec![1, 2], vec![2, 3], vec![3, 1]]), - 1
        );
    }
    #[test]
    fn even_cycle() {
        assert_eq!(
            Solution::magnificent_sets(4, vec![vec![1, 2], vec![2, 3], vec![3, 4],
            vec![4, 1]]), 3
        );
    }
    #[test]
    fn star() {
        assert_eq!(
            Solution::magnificent_sets(4, vec![vec![1, 2], vec![1, 3], vec![1, 4]]), 3
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::magnificent_sets(1, vec![]), 1);
        assert_eq!(Solution::magnificent_sets(3, vec![vec![1, 2]]), 3);
        assert_eq!(Solution::magnificent_sets(4, vec![vec![1, 2], vec![3, 4]]), 4);
    }
}
