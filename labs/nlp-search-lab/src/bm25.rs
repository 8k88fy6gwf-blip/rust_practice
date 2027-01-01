//! Inverted index with BM25 ranking over simple tokenized documents.

use std::collections::HashMap;

pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect()
}

#[derive(Debug, Clone)]
pub struct InvertedIndex {
    docs: Vec<Vec<String>>,
    postings: HashMap<String, Vec<(usize, u32)>>,
    avgdl: f64,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self { docs: Vec::new(), postings: HashMap::new(), avgdl: 0.0 }
    }
    pub fn add_document(&mut self, text: &str) -> usize {
        let id = self.docs.len();
        let tokens = tokenize(text);
        let mut tf: HashMap<String, u32> = HashMap::new();
        for t in &tokens { *tf.entry(t.clone()).or_insert(0) += 1; }
        for (term, count) in tf { self.postings.entry(term).or_default().push((id, count)); }
        let total: usize = self.docs.iter().map(|d| d.len()).sum::<usize>() + tokens.len();
        self.docs.push(tokens);
        self.avgdl = if self.docs.is_empty() { 0.0 } else { total as f64 / self.docs.len() as f64 };
        id
    }
    pub fn len(&self) -> usize { self.docs.len() }
    pub fn is_empty(&self) -> bool { self.docs.is_empty() }
    pub fn search(&self, query: &str, limit: usize) -> Vec<(usize, f64)> {
        if self.docs.is_empty() { return Vec::new(); }
        let k1 = 1.2;
        let b = 0.75;
        let n = self.docs.len() as f64;
        let mut scores: HashMap<usize, f64> = HashMap::new();
        for term in tokenize(query) {
            let Some(posts) = self.postings.get(&term) else { continue; };
            let df = posts.len() as f64;
            let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
            for &(doc, tf) in posts {
                let tf = tf as f64;
                let dl = self.docs[doc].len() as f64;
                let denom = tf + k1 * (1.0 - b + b * dl / self.avgdl.max(1.0));
                *scores.entry(doc).or_insert(0.0) += idf * tf * (k1 + 1.0) / denom;
            }
        }
        let mut ranked: Vec<(usize, f64)> = scores.into_iter().filter(|(_, s)| *s > 0.0).collect();
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        ranked.truncate(limit);
        ranked
    }
}
impl Default for InvertedIndex { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bm25_ranks_term_frequency_and_length() {
        let mut idx = InvertedIndex::new();
        idx.add_document("rust rust rust systems programming");
        idx.add_document("rust programming language");
        idx.add_document("baking bread and cakes");
        let results = idx.search("rust", 2);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0, 0, "higher tf/short doc should rank first: {:?}", results);
        assert!(results[0].1 > results[1].1);
        assert!(idx.search("nonexistent", 5).is_empty());
        assert_eq!(idx.len(), 3);
    }

    #[test]
    fn tokenizer_handles_punctuation_and_case() {
        assert_eq!(tokenize("Hello, WORLD! Rust-2026"), vec!["hello", "world", "rust", "2026"]);
        let mut idx = InvertedIndex::new();
        idx.add_document("Alpha beta alpha");
        idx.add_document("gamma delta");
        let r = idx.search("ALPHA", 5);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, 0);
    }
}
