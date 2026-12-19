#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let start = vec![1, 2, 3, 3];
        let end = vec![3, 4, 5, 6];
        let profit = vec![50, 10, 40, 70];
        assert_eq!(Solution::job_scheduling(start, end, profit), 120);
    }
    #[test]
    fn example_2() {
        let start = vec![1, 2, 3, 4, 6];
        let end = vec![3, 5, 10, 6, 9];
        let profit = vec![20, 20, 100, 70, 60];
        assert_eq!(Solution::job_scheduling(start, end, profit), 150);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::job_scheduling(vec![], vec![], vec![]), 0);
        assert_eq!(Solution::job_scheduling(vec![5], vec![9], vec![42]), 42);
        assert_eq!(
            Solution::job_scheduling(vec![1, 3, 3], vec![3, 5, 8], vec![10, 20, 100]),
            110
        );
        assert_eq!(Solution::job_scheduling(vec![1, 3], vec![3, 5], vec![10, 20]), 30);
    }
}
