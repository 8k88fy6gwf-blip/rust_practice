//! LeetCode 32. Longest Valid Parentheses (Hard)
//!
//! Stack of indices of unmatched parentheses, seeded with -1 as a base.
//! On ')' pop the matching '(' (or the base); if the stack is non-empty the
//! current run length is `i - stack.top()`, otherwise push `i` as new base.
//! Time: O(n), Space: O(n).

pub struct Solution;

impl Solution {
    pub fn longest_valid_parentheses(s: String) -> i32 {
        let mut stack: Vec<isize> = vec![-1];
        let mut best = 0usize;

        for (i, &c) in s.as_bytes().iter().enumerate() {
            if c == b'(' {
                stack.push(i as isize);
            } else {
                stack.pop();
                match stack.last() {
                    Some(&top) => best = best.max((i as isize - top) as usize),
                    None => stack.push(i as isize),
                }
            }
        }

        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::longest_valid_parentheses("(()".to_string()), 2);
        assert_eq!(
            Solution::longest_valid_parentheses(")()())".to_string()),
            4
        );
        assert_eq!(Solution::longest_valid_parentheses("".to_string()), 0);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::longest_valid_parentheses("()".to_string()), 2);
        assert_eq!(
            Solution::longest_valid_parentheses("()(()".to_string()),
            2
        );
        assert_eq!(
            Solution::longest_valid_parentheses(")(".to_string()),
            0
        );
        assert_eq!(
            Solution::longest_valid_parentheses("((()))".to_string()),
            6
        );
        assert_eq!(
            Solution::longest_valid_parentheses("()(())".to_string()),
            6
        );
    }
}
