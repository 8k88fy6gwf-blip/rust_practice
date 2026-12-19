//! LeetCode 282. Expression Add Operators (Hard)
//!
//! Backtracking over operand splits, carrying the running value and the last
//! signed term so multiplication can undo the previous addition/subtraction.
//! Leading zeros are disallowed for multi-digit operands.
//! Time: O(4^n) worst case, Space: O(n) recursion depth.

pub struct Solution;

impl Solution {
    pub fn add_operators(num: String, target: i32) -> Vec<String> {
        let bytes = num.as_bytes();
        let mut res = Vec::new();
        let mut path = String::new();
        Self::dfs(bytes, 0, 0, 0, target as i64, &mut path, &mut res);
        res
    }

    fn dfs(
        bytes: &[u8],
        pos: usize,
        cur: i64,
        prev: i64,
        target: i64,
        path: &mut String,
        res: &mut Vec<String>,
    ) {
        if pos == bytes.len() {
            if cur == target {
                res.push(path.clone());
            }
            return;
        }
        let mut val: i64 = 0;
        for i in pos..bytes.len() {
            if i > pos && bytes[pos] == b'0' {
                break; // no leading zeros
            }
            val = val * 10 + (bytes[i] - b'0') as i64;
            let mark = path.len();
            if pos == 0 {
                path.push_str(&val.to_string());
                Self::dfs(bytes, i + 1, val, val, target, path, res);
                path.truncate(mark);
            } else {
                path.push('+');
                path.push_str(&val.to_string());
                Self::dfs(bytes, i + 1, cur + val, val, target, path, res);
                path.truncate(mark);

                path.push('-');
                path.push_str(&val.to_string());
                Self::dfs(bytes, i + 1, cur - val, -val, target, path, res);
                path.truncate(mark);

                path.push('*');
                path.push_str(&val.to_string());
                Self::dfs(
                    bytes,
                    i + 1,
                    cur - prev + prev * val,
                    prev * val,
                    target,
                    path,
                    res,
                );
                path.truncate(mark);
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
            sorted(Solution::add_operators("123".into(), 6)),
            vec!["1*2*3", "1+2+3"]
        );
        assert_eq!(
            sorted(Solution::add_operators("232".into(), 8)),
            vec!["2*3+2", "2+3*2"]
        );
        assert_eq!(
            sorted(Solution::add_operators("3456237490".into(), 9191)),
            Vec::<String>::new()
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            sorted(Solution::add_operators("105".into(), 5)),
            vec!["1*0+5", "10-5"]
        );
        assert_eq!(
            sorted(Solution::add_operators("00".into(), 0)),
            sorted(vec![
                "0+0".to_string(),
                "0-0".to_string(),
                "0*0".to_string()
            ])
        );
        assert_eq!(
            sorted(Solution::add_operators("1234".into(), 1234)),
            vec!["1234"]
        );
        assert_eq!(sorted(Solution::add_operators("2".into(), 2)), vec!["2"]);
        assert!(Solution::add_operators("2".into(), 5).is_empty());
    }
}
