#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::reverse_pairs(vec![1, 3, 2, 3, 1]), 2);
        assert_eq!(Solution::reverse_pairs(vec![2, 4, 3, 5, 1]), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::reverse_pairs(vec![]), 0);
        assert_eq!(Solution::reverse_pairs(vec![1]), 0);
        assert_eq!(Solution::reverse_pairs(vec![1, 2, 3, 4]), 0);
        assert_eq!(Solution::reverse_pairs(vec![4, 3, 2, 1]), 2);
        assert_eq!(Solution::reverse_pairs(vec![- 5, - 5]), 1);
        assert_eq!(Solution::reverse_pairs(vec![i32::MAX, i32::MIN]), 1);
    }
}
