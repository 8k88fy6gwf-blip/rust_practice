//! 472. Concatenated Words (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0472_concatenated_words.rs` and run: python3 grader/grade.py grade --track hard --problem p0472_concatenated_words
struct TrieNode {
    children: [Option<usize>; 26],
    is_word: bool,
}
impl TrieNode {
    fn new() -> Self {
        todo!()
    }
}
pub struct Solution;
impl Solution {
    pub fn find_all_concatenated_words(words: Vec<String>) -> Vec<String> {
        todo!()
    }
    fn insert(trie: &mut Vec<TrieNode>, word: &str) {
        todo!()
    }
    fn min_parts(word: &str, trie: &[TrieNode]) -> u32 {
        todo!()
    }
}
