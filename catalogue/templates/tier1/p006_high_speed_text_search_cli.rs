//! Project 06 — High-Speed Text Search CLI (Substring Search Core)
//!
//! Fast KMP substring search and UTF-8 safe line matcher with optional
//! ASCII case-insensitivity.

/// A single matching line with 1-based line number and byte column offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match<'a> {
    pub line_no: usize,
    pub col_byte: usize,
    pub line: &'a str,
}

/// Returns the byte offset of the first occurrence of `needle` in `haystack`
/// using the Knuth-Morris-Pratt (KMP) algorithm in O(n + m) worst-case time.
pub fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    todo!("build LPS failure table and scan haystack in linear time")
}

/// Searches `text` line by line for `pattern`, returning matches with 1-based
/// line numbers and UTF-8 byte offsets. An empty `pattern` returns no matches.
pub fn search_lines<'a>(text: &'a str, pattern: &str, case_insensitive: bool) -> Vec<Match<'a>> {
    todo!("iterate lines and locate pattern safely without splitting UTF-8 chars")
}
