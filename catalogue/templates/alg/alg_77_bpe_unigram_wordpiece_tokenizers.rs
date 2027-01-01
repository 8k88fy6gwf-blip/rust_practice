//! Starter for BPE, WordPiece, and Unigram tokenizers.
use std::collections::{HashMap, HashSet};

pub fn train_bpe(corpus: &str, num_merges: usize) -> Vec<(String, String)> { todo!() }

#[derive(Debug, Clone)]
pub struct BpeTokenizer { pub merges: Vec<(String, String)> }
impl BpeTokenizer {
    pub fn new(merges: Vec<(String, String)>) -> Self { todo!() }
    pub fn encode_word(&self, word: &str) -> Vec<String> { todo!() }
    pub fn decode(tokens: &[String]) -> String { todo!() }
}

#[derive(Debug, Clone)]
pub struct WordPieceTokenizer { pub vocab: HashSet<String>, pub max_word_len: usize }
impl WordPieceTokenizer {
    pub fn new(vocab: &[&str]) -> Self { todo!() }
    pub fn tokenize(&self, word: &str) -> Vec<String> { todo!() }
}

#[derive(Debug, Clone)]
pub struct UnigramModel { pub scores: HashMap<String, f64>, pub unk_score: f64 }
impl UnigramModel {
    pub fn new(vocab: &[(&str, f64)]) -> Self { todo!() }
    pub fn segment(&self, word: &str) -> Vec<String> { todo!() }
    pub fn sequence_log_prob(&self, tokens: &[String]) -> f64 { todo!() }
}
