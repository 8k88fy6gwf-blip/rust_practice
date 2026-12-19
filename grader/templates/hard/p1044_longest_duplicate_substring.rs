//! 1044. Longest Duplicate Substring (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p1044_longest_duplicate_substring.rs` and run: python3 grader/grade.py grade --track hard --problem p1044_longest_duplicate_substring
pub struct Solution;
#[derive(Clone)]
struct State {
    len: usize,
    link: i32,
    next: [i32; 26],
    occ: i32,
    first_pos: usize,
}
impl Solution {
    pub fn longest_dup_substring(s: String) -> String {
        todo!()
    }
}
