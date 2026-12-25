//! Project 0.03: Word Frequency & Text Stats CLI (mini-wc) — Reference Solution.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextStats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
    pub bytes: usize,
}

pub fn compute_stats(text: &str) -> TextStats {
    TextStats {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
        bytes: text.len(),
    }
}

pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    if n == 0 {
        return Vec::new();
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    for raw in text.split_whitespace() {
        let trimmed = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(n);
    pairs
}

pub fn merge_stats(items: &[TextStats]) -> TextStats {
    items.iter().fold(TextStats::default(), |acc, s| TextStats {
        lines: acc.lines + s.lines,
        words: acc.words + s.words,
        chars: acc.chars + s.chars,
        bytes: acc.bytes + s.bytes,
    })
}
