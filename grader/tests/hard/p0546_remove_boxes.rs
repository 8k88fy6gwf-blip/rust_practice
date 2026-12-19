#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::remove_boxes(vec![1, 3, 2, 2, 2, 3, 4, 3, 1]), 23);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::remove_boxes(vec![]), 0);
        assert_eq!(Solution::remove_boxes(vec![1]), 1);
        assert_eq!(Solution::remove_boxes(vec![1, 1]), 4);
        assert_eq!(Solution::remove_boxes(vec![1, 1, 1]), 9);
        assert_eq!(Solution::remove_boxes(vec![1, 2]), 2);
        assert_eq!(Solution::remove_boxes(vec![1, 2, 1]), 5);
    }
}
