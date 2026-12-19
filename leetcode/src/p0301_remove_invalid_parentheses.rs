//! LeetCode 301. Remove Invalid Parentheses (Hard)
//!
//! First scan to compute the minimum numbers of `(` and `)` that must be
//! removed. Then DFS over the string with keep/delete choices, pruning states
//! that cannot finish balanced, while deduplicating deletions within runs of
//! identical brackets. Time: O(2^n) worst case, Space: O(n) recursion depth.

pub struct Solution;

impl Solution {
    pub fn remove_invalid_parentheses(s: String) -> Vec<String> {
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len();

        // Minimum removals needed: unmatched ')' seen, plus leftover '('.
        let mut rem_close = 0usize;
        let mut balance = 0usize;
        for &c in &chars {
            if c == '(' {
                balance += 1;
            } else if c == ')' {
                if balance > 0 {
                    balance -= 1;
                } else {
                    rem_close += 1;
                }
            }
        }
        let rem_open = balance;

        // suffix_close[i] = number of ')' in chars[i..].
        let mut suffix_close = vec![0usize; n + 1];
        for i in (0..n).rev() {
            suffix_close[i] = suffix_close[i + 1] + usize::from(chars[i] == ')');
        }

        let mut res = Vec::new();
        let mut path = String::new();
        Self::dfs(
            &chars,
            0,
            rem_open,
            rem_close,
            0,
            false,
            &suffix_close,
            &mut path,
            &mut res,
        );
        res.sort();
        res.dedup();
        res
    }

    #[allow(clippy::too_many_arguments)]
    fn dfs(
        chars: &[char],
        pos: usize,
        rem_open: usize,
        rem_close: usize,
        open_used: usize,
        prev_deleted: bool,
        suffix_close: &[usize],
        path: &mut String,
        res: &mut Vec<String>,
    ) {
        if open_used > suffix_close[pos] {
            return; // too many unmatched '(' left to ever close them all
        }
        if pos == chars.len() {
            if open_used == 0 && rem_open == 0 && rem_close == 0 {
                res.push(path.clone());
            }
            return;
        }
        let c = chars[pos];
        // Keep the current character when it can still lead to a valid string.
        match c {
            '(' => {
                path.push('(');
                Self::dfs(
                    chars,
                    pos + 1,
                    rem_open,
                    rem_close,
                    open_used + 1,
                    false,
                    suffix_close,
                    path,
                    res,
                );
                path.pop();
            }
            ')' if open_used > 0 => {
                path.push(')');
                Self::dfs(
                    chars,
                    pos + 1,
                    rem_open,
                    rem_close,
                    open_used - 1,
                    false,
                    suffix_close,
                    path,
                    res,
                );
                path.pop();
            }
            ')' => {}
            _ => {
                path.push(c);
                Self::dfs(
                    chars,
                    pos + 1,
                    rem_open,
                    rem_close,
                    open_used,
                    false,
                    suffix_close,
                    path,
                    res,
                );
                path.pop();
            }
        }
        // Delete the current character (only once per run of identical chars).
        let can_delete = match c {
            '(' => rem_open > 0,
            ')' => rem_close > 0,
            _ => false,
        };
        // Canonical choice: within a run of identical brackets, delete only a
        // prefix of the run (once one is kept, later identical ones stay).
        if can_delete && !(pos > 0 && chars[pos] == chars[pos - 1] && !prev_deleted) {
            if c == '(' {
                Self::dfs(
                    chars,
                    pos + 1,
                    rem_open - 1,
                    rem_close,
                    open_used,
                    true,
                    suffix_close,
                    path,
                    res,
                );
            } else {
                Self::dfs(
                    chars,
                    pos + 1,
                    rem_open,
                    rem_close - 1,
                    open_used,
                    true,
                    suffix_close,
                    path,
                    res,
                );
            }
        }
    }
}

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
        assert_eq!(
            Solution::remove_invalid_parentheses(")(".into()),
            vec![""]
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::remove_invalid_parentheses("".into()),
            vec![""]
        );
        assert_eq!(
            Solution::remove_invalid_parentheses("a".into()),
            vec!["a"]
        );
        assert_eq!(
            Solution::remove_invalid_parentheses("(a)((b)".into()),
            vec!["(a)(b)"]
        );
        assert_eq!(
            Solution::remove_invalid_parentheses("(((".into()),
            vec![""]
        );
        assert_eq!(
            sorted(Solution::remove_invalid_parentheses("()())()".into())),
            vec!["(())()", "()()()"]
        );
    }

    #[test]
    fn valid_input_unchanged() {
        assert_eq!(
            Solution::remove_invalid_parentheses("()(())".into()),
            vec!["()(())"]
        );
        assert_eq!(
            Solution::remove_invalid_parentheses("()".into()),
            vec!["()"]
        );
    }
}
