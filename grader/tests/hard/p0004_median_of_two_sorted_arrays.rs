#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 3], vec![2]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 2], vec![3, 4]), 2.5);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::find_median_sorted_arrays(vec![], vec![1]), 1.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![2], vec![]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![0, 0], vec![0, 0]), 0.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 2, 3], vec![]), 2.0);
        assert_eq!(Solution::find_median_sorted_arrays(vec![1, 2, 3, 4], vec![]), 2.5);
        assert_eq!(
            Solution::find_median_sorted_arrays(vec![- 5, - 3], vec![- 4, - 2]), - 3.5
        );
    }
}
