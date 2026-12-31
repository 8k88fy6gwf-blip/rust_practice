//! A minimal byte-level BPE tokenizer: train merges, encode text, decode ids.
//!
//! Used to show why tokenizers are a first-class part of the model pipeline
//! (greedy longest-match and BPE differ on how they handle multi-byte tokens).

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Bpe {
    /// Merge rules in training order: `(left, right) -> rank`.
    merges: HashMap<(String, String), usize>,
    /// Ordered list for deterministic decoding if needed later.
    pub vocab: Vec<String>,
}

impl Bpe {
    pub fn new() -> Self {
        Self {
            merges: HashMap::new(),
            vocab: Vec::new(),
        }
    }

    /// Train BPE on a corpus of tokenized words (each word a `Vec<String>` or `Vec<char>`).
    /// Input symbols are single-character strings. Returns the learned merges.
    pub fn train(words: &[Vec<String>], num_merges: usize) -> Self {
        let mut bpe = Bpe::new();
        let mut word_lists: Vec<Vec<String>> = words.to_vec();
        for rank in 0..num_merges {
            let mut pair_counts: HashMap<(String, String), usize> = HashMap::new();
            for word in &word_lists {
                for w in word.windows(2) {
                    *pair_counts
                        .entry((w[0].clone(), w[1].clone()))
                        .or_insert(0) += 1;
                }
            }
            let Some((best, _)) = pair_counts
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
            else {
                break;
            };
            bpe.merges.insert(best.clone(), rank);
            if !bpe.vocab.contains(&best.0) {
                bpe.vocab.push(best.0.clone());
            }
            if !bpe.vocab.contains(&best.1) {
                bpe.vocab.push(best.1.clone());
            }
            let merged = format!("{}{}", best.0, best.1);
            for word in &mut word_lists {
                merge_pair_in_word(word, &best, &merged);
            }
        }
        bpe
    }

    /// Encode one word (iterable of single-character strings) by repeatedly applying the
    /// lowest-rank merge currently present.
    pub fn encode_word(&self, word: &[String]) -> Vec<String> {
        let mut symbols: Vec<String> = word.to_vec();
        loop {
            let mut best: Option<(usize, usize, usize, String)> = None; // rank, start, len, merged
            for i in 0..symbols.len().saturating_sub(1) {
                if let Some(&rank) = self
                    .merges
                    .get(&(symbols[i].clone(), symbols[i + 1].clone()))
                {
                    let merged = format!("{}{}", symbols[i], symbols[i + 1]);
                    if best.as_ref().map(|b| rank < b.0).unwrap_or(true) {
                        best = Some((rank, i, 2, merged));
                    }
                }
            }
            let Some((_, start, len, merged)) = best else {
                break;
            };
            symbols.splice(start..start + len, [merged]);
        }
        symbols
    }

    /// Encode a Unicode string by treating each byte as a base symbol and encoding each
    /// whitespace-delimited chunk independently.
    pub fn encode(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for chunk in text.split_inclusive(char::is_whitespace) {
            let symbols: Vec<String> = chunk
                .chars()
                .map(|c| c.to_string())
                .collect();
            out.extend(self.encode_word(&symbols));
        }
        out
    }

    pub fn decode(tokens: &[String]) -> String {
        tokens.concat()
    }
}

impl Default for Bpe {
    fn default() -> Self {
        Self::new()
    }
}

fn merge_pair_in_word(word: &mut Vec<String>, pair: &(String, String), merged: &str) {
    let mut out = Vec::with_capacity(word.len());
    let mut i = 0;
    while i < word.len() {
        if i + 1 < word.len() && word[i] == pair.0 && word[i + 1] == pair.1 {
            out.push(merged.to_string());
            i += 2;
        } else {
            out.push(word[i].clone());
            i += 1;
        }
    }
    *word = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(w: &str) -> Vec<String> {
        w.chars().map(|c| c.to_string()).collect()
    }

    #[test]
    fn learns_frequent_character_pairs() {
        // "aaa" occurs often, so ("a","a") should be the first merge learned.
        let words = vec![chars("aaab"), chars("aaac"), chars("aaad")];
        let bpe = Bpe::train(&words, 2);
        assert_eq!(bpe.merges.get(&("a".to_string(), "a".to_string())), Some(&0));
        let encoded = bpe.encode_word(&chars("aaab"));
        // "aaab" -> merge aa -> ["aa", "a", "b"]; second merge depends on rank.
        assert!(encoded.len() < 4);
        let decoded = Bpe::decode(&encoded);
        assert_eq!(decoded, "aaab");
    }

    #[test]
    fn round_trip_on_simple_text() {
        let corpus: Vec<Vec<String>> = ["hello world", "hello there", "world hello"]
            .iter()
            .flat_map(|s| s.split_whitespace().map(chars))
            .collect();
        let bpe = Bpe::train(&corpus, 8);
        let text = "hello world";
        let encoded = bpe.encode(text);
        assert_eq!(Bpe::decode(&encoded), text);
        assert!(encoded.len() < text.chars().count());
    }

    #[test]
    fn encode_handles_unicode() {
        let corpus = vec![chars("héllo"), chars("héllo")];
        let bpe = Bpe::train(&corpus, 3);
        let text = "héllo";
        let encoded = bpe.encode(text);
        assert_eq!(Bpe::decode(&encoded), text);
    }
}
