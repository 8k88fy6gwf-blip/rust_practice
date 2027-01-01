//! Byte-pair-encoding merge training/encoding, WordPiece greedy longest-match
//! tokenization with continuation prefixes, and Unigram Viterbi segmentation.

use std::collections::{HashMap, HashSet};

pub fn train_bpe(corpus: &str, num_merges: usize) -> Vec<(String, String)> {
    let mut words: Vec<Vec<String>> = corpus
        .split_whitespace()
        .map(|w| w.chars().map(|c| c.to_string()).chain(std::iter::once("</w>".to_string())).collect())
        .collect();
    let mut merges = Vec::new();
    for _ in 0..num_merges {
        let mut pair_counts: HashMap<(String, String), usize> = HashMap::new();
        for word in &words {
            for pair in word.windows(2) {
                *pair_counts.entry((pair[0].clone(), pair[1].clone())).or_insert(0) += 1;
            }
        }
        let best = pair_counts.into_iter()
            .filter(|(_, c)| *c >= 2)
            .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            .map(|(p, _)| p);
        let (a, b) = match best { Some(p) => p, None => break };
        let merged = format!("{a}{b}");
        for word in &mut words {
            let mut out = Vec::with_capacity(word.len());
            let mut i = 0;
            while i < word.len() {
                if i + 1 < word.len() && word[i] == a && word[i + 1] == b {
                    out.push(merged.clone());
                    i += 2;
                } else {
                    out.push(word[i].clone());
                    i += 1;
                }
            }
            *word = out;
        }
        merges.push((a, b));
    }
    merges
}

#[derive(Debug, Clone)]
pub struct BpeTokenizer { pub merges: Vec<(String, String)> }
impl BpeTokenizer {
    pub fn new(merges: Vec<(String, String)>) -> Self { Self { merges } }
    pub fn encode_word(&self, word: &str) -> Vec<String> {
        let mut tokens: Vec<String> = word.chars().map(|c| c.to_string()).collect();
        for (a, b) in &self.merges {
            let merged = format!("{a}{b}");
            let mut out = Vec::new();
            let mut i = 0;
            while i < tokens.len() {
                if i + 1 < tokens.len() && &tokens[i] == a && &tokens[i + 1] == b {
                    out.push(merged.clone());
                    i += 2;
                } else {
                    out.push(tokens[i].clone());
                    i += 1;
                }
            }
            tokens = out;
        }
        tokens
    }
    pub fn decode(tokens: &[String]) -> String { tokens.concat() }
}

#[derive(Debug, Clone)]
pub struct WordPieceTokenizer { pub vocab: HashSet<String>, pub max_word_len: usize }
impl WordPieceTokenizer {
    pub fn new(vocab: &[&str]) -> Self {
        Self { vocab: vocab.iter().map(|s| s.to_string()).collect(), max_word_len: 100 }
    }
    pub fn tokenize(&self, word: &str) -> Vec<String> {
        let chars: Vec<char> = word.chars().collect();
        if chars.is_empty() { return Vec::new(); }
        if chars.len() > self.max_word_len { return vec!["[UNK]".to_string()]; }
        let mut tokens = Vec::new();
        let mut start = 0;
        while start < chars.len() {
            let mut end = chars.len();
            let mut found: Option<String> = None;
            while start < end {
                let piece: String = chars[start..end].iter().collect();
                let candidate = if start == 0 { piece } else { format!("##{piece}") };
                if self.vocab.contains(&candidate) {
                    found = Some(candidate);
                    break;
                }
                end -= 1;
            }
            match found {
                Some(tok) => { tokens.push(tok); start = end; }
                None => return vec!["[UNK]".to_string()],
            }
        }
        tokens
    }
}

#[derive(Debug, Clone)]
pub struct UnigramModel { pub scores: HashMap<String, f64>, pub unk_score: f64 }
impl UnigramModel {
    /// Weights are positive unigram probabilities/weights; stored as log-probs.
    pub fn new(vocab: &[(&str, f64)]) -> Self {
        let total: f64 = vocab.iter().map(|(_, p)| *p).sum();
        let scores = vocab.iter().map(|(s, p)| (s.to_string(), (*p / total.max(1e-12)).ln())).collect();
        Self { scores, unk_score: -20.0 }
    }
    pub fn segment(&self, word: &str) -> Vec<String> {
        let chars: Vec<char> = word.chars().collect();
        let n = chars.len();
        let mut best = vec![f64::NEG_INFINITY; n + 1];
        let mut back: Vec<Option<(usize, String)>> = vec![None; n + 1];
        best[0] = 0.0;
        for i in 0..n {
            if !best[i].is_finite() { continue; }
            for j in i + 1..=n {
                let piece: String = chars[i..j].iter().collect();
                let score = self.scores.get(&piece).copied().unwrap_or(self.unk_score);
                let cand = best[i] + score;
                if cand > best[j] {
                    best[j] = cand;
                    back[j] = Some((i, piece));
                }
            }
        }
        let mut out = Vec::new();
        let mut pos = n;
        while pos > 0 {
            if let Some((prev, piece)) = &back[pos] {
                out.push(piece.clone());
                pos = *prev;
            } else { break; }
        }
        out.reverse();
        out
    }
    pub fn sequence_log_prob(&self, tokens: &[String]) -> f64 {
        tokens.iter().map(|t| self.scores.get(t).copied().unwrap_or(self.unk_score)).sum()
    }
}
