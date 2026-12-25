//! Project 06 — High-Speed Text Search CLI (Substring Search Core) — Reference Solution

/// A single matching line with 1-based line number and byte column offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match<'a> {
    pub line_no: usize,
    pub col_byte: usize,
    pub line: &'a str,
}

fn build_lps(needle: &[u8]) -> Vec<usize> {
    let mut lps = vec![0usize; needle.len()];
    let mut len = 0;
    let mut i = 1;
    while i < needle.len() {
        if needle[i] == needle[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len > 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }
    lps
}

/// Returns the byte offset of the first occurrence of `needle` in `haystack`
/// using the Knuth-Morris-Pratt (KMP) algorithm in O(n + m) worst-case time.
pub fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    let lps = build_lps(needle);
    let mut i = 0;
    let mut j = 0;
    while i < haystack.len() {
        if haystack[i] == needle[j] {
            i += 1;
            j += 1;
            if j == needle.len() {
                return Some(i - j);
            }
        } else if j > 0 {
            j = lps[j - 1];
        } else {
            i += 1;
        }
    }
    None
}

/// Searches `text` line by line for `pattern`, returning matches with 1-based
/// line numbers and UTF-8 byte offsets. An empty `pattern` returns no matches.
pub fn search_lines<'a>(text: &'a str, pattern: &str, case_insensitive: bool) -> Vec<Match<'a>> {
    if pattern.is_empty() {
        return Vec::new();
    }
    let needle_lower = if case_insensitive {
        pattern.to_ascii_lowercase()
    } else {
        String::new()
    };
    let needle_bytes = if case_insensitive {
        needle_lower.as_bytes()
    } else {
        pattern.as_bytes()
    };

    let mut matches = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let found = if case_insensitive {
            let lowered = line.to_ascii_lowercase();
            find_bytes(lowered.as_bytes(), needle_bytes)
        } else {
            find_bytes(line.as_bytes(), needle_bytes)
        };
        if let Some(col_byte) = found {
            matches.push(Match {
                line_no: idx + 1,
                col_byte,
                line,
            });
        }
    }
    matches
}
