#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::smallest_distance_pair(vec![1, 3, 1], 1), 0);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::smallest_distance_pair(vec![1, 1, 0], 2), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::smallest_distance_pair(vec![0, 10], 1), 10);
        assert_eq!(Solution::smallest_distance_pair(vec![5, 5, 5, 5], 6), 0);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 1), 0);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 2), 5);
        assert_eq!(Solution::smallest_distance_pair(vec![1, 6, 1], 3), 5);
    }
}
