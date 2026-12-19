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
            sorted(Solution::remove_invalid_parentheses("()())()".into())),
            vec!["(())()", "()()()"]
        );
        assert_eq!(
            sorted(Solution::remove_invalid_parentheses("(a)())()".into())),
            vec!["(a())()", "(a)()()"]
        );
        assert_eq!(Solution::remove_invalid_parentheses(")(".into()), vec![""]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::remove_invalid_parentheses("".into()), vec![""]);
        assert_eq!(Solution::remove_invalid_parentheses("a".into()), vec!["a"]);
        assert_eq!(
            Solution::remove_invalid_parentheses("(a)((b)".into()), vec!["(a)(b)"]
        );
        assert_eq!(Solution::remove_invalid_parentheses("(((".into()), vec![""]);
        assert_eq!(
            sorted(Solution::remove_invalid_parentheses("()())()".into())),
            vec!["(())()", "()()()"]
        );
    }
    #[test]
    fn valid_input_unchanged() {
        assert_eq!(
            Solution::remove_invalid_parentheses("()(())".into()), vec!["()(())"]
        );
        assert_eq!(Solution::remove_invalid_parentheses("()".into()), vec!["()"]);
    }
}
