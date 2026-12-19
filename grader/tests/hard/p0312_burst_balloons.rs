#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::max_coins(vec![3, 1, 5, 8]), 167);
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::max_coins(vec![1, 5]), 10);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_coins(vec![]), 0);
        assert_eq!(Solution::max_coins(vec![7]), 7);
        assert_eq!(Solution::max_coins(vec![0]), 0);
        assert_eq!(Solution::max_coins(vec![1, 1, 1]), 3);
        assert_eq!(Solution::max_coins(vec![- 1, - 2]), 1);
    }
}
