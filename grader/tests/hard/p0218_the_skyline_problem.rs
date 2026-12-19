#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn example_1() {
        let buildings = vec![
            vec![2, 9, 10], vec![3, 7, 15], vec![5, 12, 12], vec![15, 20, 10], vec![19,
            24, 8],
        ];
        let expected = vec![
            vec![2, 10], vec![3, 15], vec![7, 12], vec![12, 0], vec![15, 10], vec![20,
            8], vec![24, 0],
        ];
        assert_eq!(Solution::get_skyline(buildings), expected);
    }
    #[test]
    fn same_start_point() {
        let buildings = vec![vec![0, 2, 3], vec![0, 3, 5]];
        let expected = vec![vec![0, 5], vec![3, 0]];
        assert_eq!(Solution::get_skyline(buildings), expected);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::get_skyline(vec![]), Vec::< Vec < i32 >>::new());
        assert_eq!(
            Solution::get_skyline(vec![vec![0, 1, 3]]), vec![vec![0, 3], vec![1, 0]]
        );
        assert_eq!(
            Solution::get_skyline(vec![vec![0, 2, 5], vec![2, 4, 5]]), vec![vec![0, 5],
            vec![4, 0]]
        );
    }
}
