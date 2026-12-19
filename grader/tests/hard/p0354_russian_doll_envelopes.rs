#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let env = vec![vec![5, 4], vec![6, 4], vec![6, 7], vec![2, 3]];
        assert_eq!(Solution::max_envelopes(env), 3);
    }
    #[test]
    fn example_2() {
        let env = vec![vec![1, 1], vec![1, 1], vec![1, 1]];
        assert_eq!(Solution::max_envelopes(env), 1);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_envelopes(vec![]), 0);
        assert_eq!(Solution::max_envelopes(vec![vec![2, 3]]), 1);
        assert_eq!(Solution::max_envelopes(vec![vec![1, 2], vec![1, 3], vec![1, 4]]), 1);
        assert_eq!(Solution::max_envelopes(vec![vec![1, 1], vec![2, 2], vec![3, 3]]), 3);
    }
}
