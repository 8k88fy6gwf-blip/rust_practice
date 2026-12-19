#[cfg(test)]
mod tests {
    use super::*;
    fn assert_close(actual: Vec<f64>, expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-9, "expected {e}, got {a}");
        }
    }
    #[test]
    fn leetcode_examples() {
        assert_close(
            Solution::median_sliding_window(vec![1, 3, - 1, - 3, 5, 3, 6, 7], 3),
            &[1.0, -1.0, -1.0, 3.0, 5.0, 6.0],
        );
        assert_close(
            Solution::median_sliding_window(vec![1, 2, 3, 4, 2, 3, 1, 4, 2], 3),
            &[2.0, 3.0, 3.0, 3.0, 2.0, 3.0, 2.0],
        );
    }
    #[test]
    fn edge_cases() {
        assert_close(Solution::median_sliding_window(vec![1, 2, 3, 4], 4), &[2.5]);
        assert_close(Solution::median_sliding_window(vec![5, 5, 5], 2), &[5.0, 5.0]);
        assert_close(Solution::median_sliding_window(vec![7], 1), &[7.0]);
        assert_close(
            Solution::median_sliding_window(vec![4, 1, 3, 2], 2),
            &[2.5, 2.0, 2.5],
        );
        assert_eq!(Solution::median_sliding_window(vec![], 0), Vec::< f64 >::new());
    }
}
