#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert!(Solution::judge_point_24(vec![4, 1, 8, 7]));
        assert!(! Solution::judge_point_24(vec![1, 2, 1, 2]));
    }
    #[test]
    fn edge_cases() {
        assert!(Solution::judge_point_24(vec![3, 3, 8, 8]));
        assert!(! Solution::judge_point_24(vec![1, 1, 1, 1]));
        assert!(Solution::judge_point_24(vec![1, 2, 3, 4]));
        assert!(Solution::judge_point_24(vec![6, 6, 6, 6]));
        assert!(! Solution::judge_point_24(vec![1, 1, 1, 9]));
    }
}
