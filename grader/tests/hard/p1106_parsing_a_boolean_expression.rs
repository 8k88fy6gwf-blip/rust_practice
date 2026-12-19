#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leetcode_examples() {
        assert!(Solution::parse_bool_expr("!(f)".into()));
        assert!(Solution::parse_bool_expr("|(f,t)".into()));
        assert!(! Solution::parse_bool_expr("&(t,f)".into()));
        assert!(! Solution::parse_bool_expr("|(&(t,f,t),!(t))".into()));
    }
    #[test]
    fn nested_and_single_operand_expressions() {
        assert!(Solution::parse_bool_expr("t".into()));
        assert!(! Solution::parse_bool_expr("f".into()));
        assert!(Solution::parse_bool_expr("!(!(t))".into()));
        assert!(Solution::parse_bool_expr("&(t)".into()));
        assert!(! Solution::parse_bool_expr("|(f)".into()));
        assert!(Solution::parse_bool_expr("&(&(t,t),!(|(f,f)))".into()));
        assert!(Solution::parse_bool_expr("!(&(!(t),|(f,f)))".into()));
    }
}
