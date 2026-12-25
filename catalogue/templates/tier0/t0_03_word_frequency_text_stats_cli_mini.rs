//! Project 0.03: Word Frequency & Text Stats CLI (mini-wc).
//!
//! Count lines, words, UTF-8 characters, bytes, and top-N normalized word
//! frequencies without allocating per-token copies unnecessarily.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextStats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
    pub bytes: usize,
}

/// Compute line, word, UTF-8 char, and byte counts for `text`.
pub fn compute_stats(text: &str) -> TextStats {
    let _ = text;
    todo!()
}

/// Return up to `n` most frequent lowercased words (punctuation trimmed).
/// Ties are broken alphabetically ascending.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let _ = (text, n);
    todo!()
}

/// Merge multiple `TextStats` values into a grand total.
pub fn merge_stats(items: &[TextStats]) -> TextStats {
    let _ = items;
    todo!()
}
