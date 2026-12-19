//! LeetCode 1106. Parsing A Boolean Expression (Hard)
//!
//! Single-pass iterative evaluation with a stack of operator frames. Literal
//! values are folded into the current frame; each ')' finalizes one frame and
//! feeds its result to the parent frame. Handles arbitrary nesting without
//! recursion.
//! Time O(n), space O(n).

pub struct Solution;

fn consume(frames: &mut Vec<(char, bool)>, result: &mut Option<bool>, value: bool) {
    if let Some((op, acc)) = frames.last_mut() {
        *acc = match *op {
            '&' => *acc && value,
            '|' => *acc || value,
            '!' => !value,
            _ => value,
        };
    } else {
        *result = Some(value);
    }
}

impl Solution {
    pub fn parse_bool_expr(expression: String) -> bool {
        let mut frames: Vec<(char, bool)> = Vec::new();
        let mut result = None;

        for ch in expression.chars() {
            match ch {
                't' => consume(&mut frames, &mut result, true),
                'f' => consume(&mut frames, &mut result, false),
                '&' | '|' | '!' => frames.push((ch, ch == '&')),
                ')' => {
                    if let Some((_, acc)) = frames.pop() {
                        consume(&mut frames, &mut result, acc);
                    }
                }
                // '(' and ',' only delimit operands, which are folded as read.
                _ => {}
            }
        }

        result.unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert!(Solution::parse_bool_expr("!(f)".into()));
        assert!(Solution::parse_bool_expr("|(f,t)".into()));
        assert!(!Solution::parse_bool_expr("&(t,f)".into()));
        assert!(!Solution::parse_bool_expr("|(&(t,f,t),!(t))".into()));
    }

    #[test]
    fn nested_and_single_operand_expressions() {
        assert!(Solution::parse_bool_expr("t".into()));
        assert!(!Solution::parse_bool_expr("f".into()));
        assert!(Solution::parse_bool_expr("!(!(t))".into()));
        assert!(Solution::parse_bool_expr("&(t)".into()));
        assert!(!Solution::parse_bool_expr("|(f)".into()));
        assert!(Solution::parse_bool_expr("&(&(t,t),!(|(f,f)))".into()));
        // !(&(false, false)) = !(false) = true
        assert!(Solution::parse_bool_expr("!(&(!(t),|(f,f)))".into()));
    }
}
