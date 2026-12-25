//! Project 31: Full-Text Inverted Index & BM25 Search Engine

use std::collections::HashMap;

pub fn vbyte_encode(nums: &[u32]) -> Vec<u8> {
    let mut out = Vec::new();
    for &mut_n in nums {
        let mut n = mut_n;
        loop {
            let mut byte = (n & 0x7F) as u8;
            n >>= 7;
            if n == 0 {
                byte |= 0x80;
                out.push(byte);
                break;
            }
            out.push(byte);
        }
    }
    out
}

pub fn vbyte_decode(bytes: &[u8]) -> Result<Vec<u32>, &'static str> {
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut shift: u32 = 0;
    for &b in bytes {
        if shift >= 35 {
            return Err("varbyte overflow");
        }
        let low = (b & 0x7F) as u32;
        if shift == 28 && low > 0x0F {
            return Err("varbyte overflow");
        }
        acc |= low << shift;
        if (b & 0x80) != 0 {
            out.push(acc);
            acc = 0;
            shift = 0;
        } else {
            shift += 7;
        }
    }
    if shift != 0 {
        return Err("truncated varbyte");
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    pub doc_id: u32,
    pub term_freq: u32,
}

fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase())
        .collect()
}

#[derive(Debug, Default)]
pub struct InvertedIndex {
    postings: HashMap<String, Vec<Posting>>,
    doc_lengths: HashMap<u32, usize>,
    total_tokens: usize,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_document(&mut self, doc_id: u32, text: &str) {
        let tokens = tokenize(text);
        self.total_tokens += tokens.len();
        self.doc_lengths.insert(doc_id, tokens.len());

        let mut tf: HashMap<String, u32> = HashMap::new();
        for tok in tokens {
            *tf.entry(tok).or_insert(0) += 1;
        }
        for (term, term_freq) in tf {
            self.postings
                .entry(term)
                .or_default()
                .push(Posting { doc_id, term_freq });
        }
    }

    pub fn doc_count(&self) -> usize {
        self.doc_lengths.len()
    }

    pub fn doc_freq(&self, term: &str) -> usize {
        let key = term.to_ascii_lowercase();
        self.postings.get(&key).map_or(0, Vec::len)
    }

    pub fn search(&self, query: &str, top_k: usize) -> Vec<(u32, f64)> {
        let n = self.doc_lengths.len() as f64;
        if n == 0.0 || top_k == 0 {
            return Vec::new();
        }
        let avgdl = (self.total_tokens as f64 / n).max(1e-9);
        let k1 = 1.2;
        let b = 0.75;

        let mut scores: HashMap<u32, f64> = HashMap::new();
        let mut seen = tokenize(query);
        seen.sort();
        seen.dedup();

        for term in seen {
            let Some(list) = self.postings.get(&term) else {
                continue;
            };
            let df = list.len() as f64;
            let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
            for p in list {
                let dl = self.doc_lengths[&p.doc_id] as f64;
                let tf = p.term_freq as f64;
                let denom = tf + k1 * (1.0 - b + b * dl / avgdl);
                let contribution = idf * (tf * (k1 + 1.0)) / denom;
                *scores.entry(p.doc_id).or_insert(0.0) += contribution;
            }
        }

        let mut results: Vec<(u32, f64)> = scores.into_iter().collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        results.truncate(top_k);
        results
    }
}
