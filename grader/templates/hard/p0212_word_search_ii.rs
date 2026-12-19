//! 212. Word Search II (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0212_word_search_ii.rs` and run: python3 grader/grade.py grade --track hard --problem p0212_word_search_ii
pub struct Solution;
impl Solution {
    pub fn find_words(board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        todo!()
    }
    fn dfs(
        r: isize,
        c: isize,
        node: usize,
        board: &mut Vec<Vec<char>>,
        next: &[[usize; 26]],
        terminal: &mut [Option<String>],
        res: &mut Vec<String>,
    ) {
        todo!()
    }
}
