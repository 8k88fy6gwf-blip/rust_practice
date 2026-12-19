#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        assert_eq!(Solution::min_refuel_stops(1, 1, vec![]), 0);
        assert_eq!(
            Solution::min_refuel_stops(100, 10, vec![vec![10, 60], vec![20, 30], vec![30,
            30], vec![60, 40]]), 2
        );
        assert_eq!(
            Solution::min_refuel_stops(100, 50, vec![vec![25, 25], vec![50, 50]]), 1
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_refuel_stops(100, 1, vec![vec![10, 100]]), - 1);
        assert_eq!(Solution::min_refuel_stops(10, 5, vec![vec![5, 0], vec![8, 0]]), - 1);
        assert_eq!(
            Solution::min_refuel_stops(200, 50, vec![vec![25, 25], vec![100, 100]]), - 1
        );
        assert_eq!(Solution::min_refuel_stops(200, 50, vec![vec![50, 150]]), 1);
        assert_eq!(Solution::min_refuel_stops(1000, 0, vec![vec![0, 1000]]), 1);
    }
}
