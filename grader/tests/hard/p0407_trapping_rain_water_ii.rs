#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        let map1 = vec![
            vec![1, 4, 3, 1, 3, 2], vec![3, 2, 1, 3, 2, 4], vec![2, 3, 3, 2, 3, 1],
        ];
        assert_eq!(Solution::trap_rain_water(map1), 4);
        let map2 = vec![
            vec![3, 3, 3, 3, 3], vec![3, 2, 2, 2, 3], vec![3, 2, 1, 2, 3], vec![3, 2, 2,
            2, 3], vec![3, 3, 3, 3, 3],
        ];
        assert_eq!(Solution::trap_rain_water(map2), 10);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::trap_rain_water(vec![vec![1, 1], vec![1, 1]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![vec![5]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![vec![1, 2, 3]]), 0);
        assert_eq!(Solution::trap_rain_water(vec![]), 0);
        assert_eq!(
            Solution::trap_rain_water(vec![vec![5, 5, 5, 5], vec![5, 0, 0, 5], vec![5, 5,
            5, 5],]), 10
        );
        assert_eq!(
            Solution::trap_rain_water(vec![vec![5, 5, 5, 5, 5], vec![5, 0, 0, 0, 5],
            vec![5, 5, 5, 5, 5],]), 15
        );
        assert_eq!(
            Solution::trap_rain_water(vec![vec![5, 5, 5, 5, 5], vec![5, 0, 1, 0, 5],
            vec![5, 5, 5, 5, 5],]), 14
        );
    }
}
