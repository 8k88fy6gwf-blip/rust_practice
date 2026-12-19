#[cfg(test)]
mod tests {
    use super::Solution;
    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }
    #[test]
    fn examples() {
        assert_eq!(
            sorted(Solution::add_operators("123".into(), 6)), vec!["1*2*3", "1+2+3"]
        );
        assert_eq!(
            sorted(Solution::add_operators("232".into(), 8)), vec!["2*3+2", "2+3*2"]
        );
        assert_eq!(
            sorted(Solution::add_operators("3456237490".into(), 9191)), Vec::< String
            >::new()
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            sorted(Solution::add_operators("105".into(), 5)), vec!["1*0+5", "10-5"]
        );
        assert_eq!(
            sorted(Solution::add_operators("00".into(), 0)), sorted(vec!["0+0"
            .to_string(), "0-0".to_string(), "0*0".to_string()])
        );
        assert_eq!(sorted(Solution::add_operators("1234".into(), 1234)), vec!["1234"]);
        assert_eq!(sorted(Solution::add_operators("2".into(), 2)), vec!["2"]);
        assert!(Solution::add_operators("2".into(), 5).is_empty());
    }
}
