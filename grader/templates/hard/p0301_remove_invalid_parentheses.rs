//! 301. Remove Invalid Parentheses (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0301_remove_invalid_parentheses.rs` and run: python3 grader/grade.py grade --track hard --problem p0301_remove_invalid_parentheses
pub struct Solution;
impl Solution {
    pub fn remove_invalid_parentheses(s: String) -> Vec<String> {
        todo!()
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
        todo!()
    }
}
