//! Project 31: Full-Text Inverted Index & BM25 Search Engine
//!
//! Implement a variable-byte integer codec for posting compression and an
//! in-memory inverted index supporting BM25 ranked search.

use std::collections::HashMap;

/// Encode a slice of unsigned integers using variable-byte (7-bit payload + MSB continuation) coding.
pub fn vbyte_encode(nums: &[u32]) -> Vec<u8> {
    todo!()
}

/// Decode a variable-byte encoded buffer back into `u32` values.
pub fn vbyte_decode(bytes: &[u8]) -> Result<Vec<u32>, &'static str> {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    pub doc_id: u32,
    pub term_freq: u32,
}

#[derive(Debug, Default)]
pub struct InvertedIndex {
    postings: HashMap<String, Vec<Posting>>,
    doc_lengths: HashMap<u32, usize>,
    total_tokens: usize,
}

impl InvertedIndex {
    pub fn new() -> Self {
        todo!()
    }

    /// Tokenize `text` (ASCII alphanumeric lowercased) and index it under `doc_id`.
    pub fn add_document(&mut self, doc_id: u32, text: &str) {
        todo!()
    }

    pub fn doc_count(&self) -> usize {
        todo!()
    }

    pub fn doc_freq(&self, term: &str) -> usize {
        todo!()
    }

    /// Score matching documents using Okapi BM25 (`k1 = 1.2`, `b = 0.75`) and return top `top_k`
    /// results sorted by descending score (tie-broken by ascending `doc_id`).
    pub fn search(&self, query: &str, top_k: usize) -> Vec<(u32, f64)> {
        todo!()
    }
}
