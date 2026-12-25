//! LC-08: Arena-Backed Trie & Prefix Autocomplete Engine.
//!
//! Pure-`std` flat-arena prefix tree over lowercase ASCII letters `'a'..='z'`
//! supporting exact lookup, prefix checks, prefix counts, and `.` wildcard search.

const NONE: usize = usize::MAX;

#[allow(dead_code)]
#[derive(Clone)]
struct TrieNode {
    children: [usize; 26],
    prefix_count: usize,
    is_word: bool,
}

/// Arena-backed prefix tree avoiding pointer chasing and `Rc<RefCell<_>>`.
pub struct Trie {
    nodes: Vec<TrieNode>,
}

impl Default for Trie {
    fn default() -> Self {
        Self::new()
    }
}

impl Trie {
    /// Create an empty trie with only the root node.
    pub fn new() -> Self {
        let _ = NONE;
        let _ = TrieNode {
            children: [NONE; 26],
            prefix_count: 0,
            is_word: false,
        };
        todo!()
    }

    /// Insert a lowercase ASCII word (`'a'..='z'`). Duplicates are ignored for
    /// `prefix_count` tracking only if already present.
    pub fn insert(&mut self, word: &str) {
        let _ = (&mut self.nodes, word);
        todo!()
    }

    /// Return `true` if `word` was inserted as a complete word.
    pub fn contains(&self, word: &str) -> bool {
        let _ = (&self.nodes, word);
        todo!()
    }

    /// Return `true` if at least one inserted word begins with `prefix`.
    pub fn starts_with(&self, prefix: &str) -> bool {
        let _ = (&self.nodes, prefix);
        todo!()
    }

    /// Return the number of distinct inserted words starting with `prefix`.
    pub fn count_prefix(&self, prefix: &str) -> usize {
        let _ = (&self.nodes, prefix);
        todo!()
    }

    /// Return `true` if any inserted word matches `pattern`, where `'.'` matches
    /// any single lowercase ASCII letter `'a'..='z'`.
    pub fn search_wildcard(&self, pattern: &str) -> bool {
        let _ = (&self.nodes, pattern);
        todo!()
    }
}
