#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::largest_rectangle_area(vec![2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 4]), 4);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::largest_rectangle_area(vec![]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![0]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![5]), 5);
        assert_eq!(Solution::largest_rectangle_area(vec![1, 1, 1, 1]), 4);
        assert_eq!(Solution::largest_rectangle_area(vec![5, 4, 3, 2, 1]), 9);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 1, 2]), 3);
        assert_eq!(Solution::largest_rectangle_area(vec![0, 9, 0]), 9);
    }
}
