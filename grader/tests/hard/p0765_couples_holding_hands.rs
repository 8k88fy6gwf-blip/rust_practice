#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::min_swaps_couples(vec![0, 2, 1, 3]), 1);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::min_swaps_couples(vec![3, 2, 0, 1]), 0);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_swaps_couples(vec![1, 0]), 0);
        assert_eq!(Solution::min_swaps_couples(vec![0, 1, 2, 3]), 0);
        assert_eq!(Solution::min_swaps_couples(vec![1, 2, 0, 3]), 1);
        assert_eq!(Solution::min_swaps_couples(vec![0, 2, 4, 1, 3, 5]), 2);
        assert_eq!(Solution::min_swaps_couples(vec![5, 4, 3, 2, 1, 0]), 0);
        assert_eq!(Solution::min_swaps_couples(vec![5, 0, 4, 1, 3, 2]), 1);
    }
}
