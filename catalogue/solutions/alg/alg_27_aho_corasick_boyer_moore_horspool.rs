//! ALG-27: Aho-Corasick & Boyer-Moore-Horspool.
//!
//! Pure-`std` multi-pattern Aho-Corasick automaton with BFS failure links
//! (reporting all overlapping matches in a single pass).

use std::collections::VecDeque;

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
        let mut nodes = vec![AcNode::default()];
        let mut patterns_len = Vec::with_capacity(patterns.len());

        for (pid, pat) in patterns.iter().enumerate() {
            let bytes = pat.as_ref();
            patterns_len.push(bytes.len());
            if bytes.is_empty() {
                continue;
            }
            let mut cur = 0usize;
            for &b in bytes {
                let c = b as usize;
                let nxt = if let Some(existing) = nodes[cur].next[c] {
                    existing
                } else {
                    let id = nodes.len();
                    nodes.push(AcNode::default());
                    nodes[cur].next[c] = Some(id);
                    id
                };
                cur = nxt;
            }
            nodes[cur].outputs.push(pid);
        }

        // BFS to populate failure links and merge output chains.
        let mut queue = VecDeque::new();
        for c in 0..256 {
            if let Some(child) = nodes[0].next[c] {
                nodes[child].fail = 0;
                queue.push_back(child);
            } else {
                nodes[0].next[c] = Some(0);
            }
        }

        while let Some(u) = queue.pop_front() {
            for c in 0..256 {
                if let Some(v) = nodes[u].next[c] {
                    let mut f = nodes[u].fail;
                    while nodes[f].next[c].is_none() {
                        f = nodes[f].fail;
                    }
                    let target = nodes[f].next[c].unwrap_or(0);
                    nodes[v].fail = target;
                    let inherited = nodes[target].outputs.clone();
                    nodes[v].outputs.extend(inherited);
                    queue.push_back(v);
                }
            }
        }

        Self {
            patterns_len,
            nodes,
        }
    }

    /// Find all (including overlapping) matches in `text` in a single `O(n + z)` pass.
    pub fn find_all(&self, text: &[u8]) -> Vec<Match> {
        let mut state = 0usize;
        let mut matches = Vec::new();
        for (i, &b) in text.iter().enumerate() {
            let c = b as usize;
            while self.nodes[state].next[c].is_none() {
                state = self.nodes[state].fail;
            }
            state = self.nodes[state].next[c].unwrap_or(0);
            let end = i + 1;
            for &pid in &self.nodes[state].outputs {
                let len = self.patterns_len[pid];
                matches.push(Match {
                    pattern_id: pid,
                    start: end - len,
                    end,
                });
            }
        }
        matches
    }
}
