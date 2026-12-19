#[cfg(test)]
mod tests {
    use super::Solution;
    #[test]
    fn examples() {
        assert_eq!(Solution::calculate("1 + 1".to_string()), 2);
        assert_eq!(Solution::calculate(" 2-1 + 2 ".to_string()), 3);
        assert_eq!(Solution::calculate("(1+(4+5+2)-3)+(6+8)".to_string()), 23);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::calculate("2147483647".to_string()), i32::MAX);
        assert_eq!(Solution::calculate("1-(     -2)".to_string()), 3);
        assert_eq!(Solution::calculate("0".to_string()), 0);
        assert_eq!(Solution::calculate("(1)".to_string()), 1);
        assert_eq!(Solution::calculate("10 - (4 + (2 - 1))".to_string()), 5);
        assert_eq!(Solution::calculate("-2+ 1".to_string()), - 1);
    }
}
