#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let matrix = vec![vec![9, 9, 4], vec![6, 6, 8], vec![2, 1, 1]];
        assert_eq!(Solution::longest_increasing_path(matrix), 4);
    }
    #[test]
    fn example_2() {
        let matrix = vec![vec![3, 4, 5], vec![3, 2, 6], vec![2, 2, 1]];
        assert_eq!(Solution::longest_increasing_path(matrix), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::longest_increasing_path(vec![]), 0);
        assert_eq!(Solution::longest_increasing_path(vec![vec![]]), 0);
        assert_eq!(Solution::longest_increasing_path(vec![vec![5]]), 1);
        assert_eq!(Solution::longest_increasing_path(vec![vec![1, 1], vec![1, 1]]), 1);
        assert_eq!(Solution::longest_increasing_path(vec![vec![1, 2], vec![4, 3]]), 4);
    }
}
