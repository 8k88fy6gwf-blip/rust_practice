//! LeetCode 224. Basic Calculator (Hard)
//!
//! Single left-to-right scan with a stack holding the accumulated result and
//! sign before each opening parenthesis. Time: O(n), Space: O(n).

pub struct Solution;

impl Solution {
    pub fn calculate(s: String) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        let mut result = 0i32;
        let mut sign = 1i32;
        let mut num = 0i32;
        for b in s.bytes() {
            match b {
                b'0'..=b'9' => num = num * 10 + (b - b'0') as i32,
                b'+' | b'-' => {
                    result += sign * num;
                    num = 0;
                    sign = if b == b'+' { 1 } else { -1 };
                }
                b'(' => {
                    stack.push(result);
                    stack.push(sign);
                    result = 0;
                    sign = 1;
                }
                b')' => {
                    result += sign * num;
                    num = 0;
                    let outer_sign = stack.pop().unwrap();
                    let outer_result = stack.pop().unwrap();
                    result = outer_result + outer_sign * result;
                }
                _ => {} // spaces
            }
        }
        result + sign * num
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::calculate("1 + 1".to_string()), 2);
        assert_eq!(Solution::calculate(" 2-1 + 2 ".to_string()), 3);
        assert_eq!(
            Solution::calculate("(1+(4+5+2)-3)+(6+8)".to_string()),
            23
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::calculate("2147483647".to_string()), i32::MAX);
        assert_eq!(Solution::calculate("1-(     -2)".to_string()), 3);
        assert_eq!(Solution::calculate("0".to_string()), 0);
        assert_eq!(Solution::calculate("(1)".to_string()), 1);
        assert_eq!(Solution::calculate("10 - (4 + (2 - 1))".to_string()), 5);
        assert_eq!(Solution::calculate("-2+ 1".to_string()), -1);
    }
}
