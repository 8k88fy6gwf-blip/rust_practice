#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let routes = vec![vec![1, 2, 7], vec![3, 6, 7]];
        assert_eq!(Solution::num_buses_to_destination(routes, 1, 6), 2);
    }
    #[test]
    fn example_2() {
        let routes = vec![
            vec![7, 12], vec![4, 5, 15], vec![6], vec![15, 19], vec![9, 12, 13],
        ];
        assert_eq!(Solution::num_buses_to_destination(routes, 15, 12), - 1);
    }
    #[test]
    fn edge_cases() {
        let routes = vec![vec![1, 2, 3], vec![3, 4]];
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 1), 0);
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 3), 1);
        assert_eq!(Solution::num_buses_to_destination(routes.clone(), 1, 4), 2);
        assert_eq!(Solution::num_buses_to_destination(routes, 5, 6), - 1);
        assert_eq!(Solution::num_buses_to_destination(Vec::new(), 1, 2), - 1);
        assert_eq!(Solution::num_buses_to_destination(vec![vec![1, 2]], 2, 2), 0);
    }
}
