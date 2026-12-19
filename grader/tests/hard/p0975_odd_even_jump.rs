#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::odd_even_jumps(vec![10, 13, 12, 14, 15]), 2);
        assert_eq!(Solution::odd_even_jumps(vec![2, 3, 1, 1, 4]), 3);
        assert_eq!(Solution::odd_even_jumps(vec![5, 1, 3, 4, 2]), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::odd_even_jumps(vec![1]), 1);
        assert_eq!(Solution::odd_even_jumps(vec![1, 2, 3, 4, 5]), 2);
        assert_eq!(Solution::odd_even_jumps(vec![5, 4, 3, 2, 1]), 1);
        assert_eq!(Solution::odd_even_jumps(vec![7, 7, 7]), 3);
    }
}
