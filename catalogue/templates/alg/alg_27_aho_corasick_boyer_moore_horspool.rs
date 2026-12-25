//! ALG-27: Aho-Corasick & Boyer-Moore-Horspool.
//!
//! Pure-`std` multi-pattern Aho-Corasick automaton with BFS failure links
//! (reporting all overlapping matches in a single pass).

/// A single match returned by `AhoCorasick::find_all`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub pattern_id: usize,
    pub start: usize,
    pub end: usize,
}

/// Byte-level Aho-Corasick multi-pattern automaton.
#[derive(Debug, Clone)]
pub struct AhoCorasick {
    patterns_len: Vec<usize>,
    // Implement trie nodes, failure links, and output lists inside this struct.
    nodes: Vec<AcNode>,
}

#[derive(Debug, Clone)]
struct AcNode {
    next: [Option<usize>; 256],
    fail: usize,
    outputs: Vec<usize>,
}

impl Default for AcNode {
    fn default() -> Self {
        Self {
            next: [None; 256],
            fail: 0,
            outputs: Vec::new(),
        }
    }
}

impl AhoCorasick {
    /// Build the trie and compute BFS failure links for all `patterns`.
    /// Empty patterns are ignored.
    pub fn build<S: AsRef<[u8]>>(patterns: &[S]) -> Self {
        let _ = patterns;
        todo!()
    }

    /// Find all (including overlapping) matches in `text` in a single `O(n + z)` pass.
    pub fn find_all(&self, text: &[u8]) -> Vec<Match> {
        let _ = text;
        todo!()
    }
}
