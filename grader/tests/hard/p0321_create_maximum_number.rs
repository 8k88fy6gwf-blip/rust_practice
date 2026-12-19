#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(
            Solution::max_number(vec![3, 4, 6, 5], vec![9, 1, 2, 5, 8, 3], 5), vec![9, 8,
            6, 5, 3]
        );
    }
    #[test]
    fn example_2() {
        assert_eq!(
            Solution::max_number(vec![6, 7], vec![6, 0, 4], 5), vec![6, 7, 6, 0, 4]
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_number(vec![2, 5, 6, 4], vec![], 3), vec![5, 6, 4]);
        assert_eq!(Solution::max_number(vec![], vec![2, 5, 6, 4], 3), vec![5, 6, 4]);
        assert_eq!(Solution::max_number(vec![1, 2], vec![3, 4], 0), Vec::< i32 >::new());
        assert_eq!(Solution::max_number(vec![2, 2], vec![2, 2], 4), vec![2, 2, 2, 2]);
        assert_eq!(Solution::max_number(vec![0], vec![0], 2), vec![0, 0]);
    }
}
