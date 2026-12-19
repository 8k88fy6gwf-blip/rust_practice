#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert!(Solution::can_cross(vec![0, 1, 3, 5, 6, 8, 12, 17]));
        assert!(! Solution::can_cross(vec![0, 1, 2, 3, 4, 8, 9, 11]));
    }
    #[test]
    fn edge_cases() {
        assert!(Solution::can_cross(vec![0, 1]));
        assert!(! Solution::can_cross(vec![0, 2]));
        assert!(Solution::can_cross(vec![0]));
        assert!(Solution::can_cross(vec![0, 1, 2]));
        assert!(! Solution::can_cross(vec![0, 1, 3, 6, 11]));
    }
}
