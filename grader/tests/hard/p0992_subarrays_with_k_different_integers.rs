#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 1, 2, 3], 2), 7);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 1, 3, 4], 3), 3);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 1, 1], 1), 6);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 1, 1], 2), 0);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 3], 0), 0);
        assert_eq!(Solution::subarrays_with_k_distinct(vec![1, 2, 3], 5), 0);
    }
}
