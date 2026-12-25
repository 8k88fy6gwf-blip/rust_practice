//! LC-08: Arena-Backed Trie & Prefix Autocomplete Engine.

const NONE: usize = usize::MAX;

#[derive(Clone)]
struct TrieNode {
    children: [usize; 26],
    prefix_count: usize,
    is_word: bool,
}

impl TrieNode {
    fn new() -> Self {
        Self {
            children: [NONE; 26],
            prefix_count: 0,
            is_word: false,
        }
    }
}

pub struct Trie {
    nodes: Vec<TrieNode>,
}

impl Default for Trie {
    fn default() -> Self {
        Self::new()
    }
}

impl Trie {
    pub fn new() -> Self {
        Self {
            nodes: vec![TrieNode::new()],
        }
    }

    fn walk(&self, s: &str) -> Option<usize> {
        let mut cur = 0usize;
        for &b in s.as_bytes() {
            if !b.is_ascii_lowercase() {
                return None;
            }
            let next = self.nodes[cur].children[(b - b'a') as usize];
            if next == NONE {
                return None;
            }
            cur = next;
        }
        Some(cur)
    }

    pub fn insert(&mut self, word: &str) {
        assert!(
            word.bytes().all(|b| b.is_ascii_lowercase()),
            "trie expects lowercase ASCII words"
        );
        if self.contains(word) {
            return;
        }
        let mut cur = 0usize;
        self.nodes[0].prefix_count += 1;
        for &b in word.as_bytes() {
            let idx = (b - b'a') as usize;
            let mut next = self.nodes[cur].children[idx];
            if next == NONE {
                next = self.nodes.len();
                self.nodes.push(TrieNode::new());
                self.nodes[cur].children[idx] = next;
            }
            cur = next;
            self.nodes[cur].prefix_count += 1;
        }
        self.nodes[cur].is_word = true;
    }

    pub fn contains(&self, word: &str) -> bool {
        self.walk(word).is_some_and(|id| self.nodes[id].is_word)
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        self.walk(prefix).is_some()
    }

    pub fn count_prefix(&self, prefix: &str) -> usize {
        self.walk(prefix).map_or(0, |id| self.nodes[id].prefix_count)
    }

    pub fn search_wildcard(&self, pattern: &str) -> bool {
        fn dfs(nodes: &[TrieNode], node_id: usize, pat: &[u8]) -> bool {
            let Some((&b, rest)) = pat.split_first() else {
                return nodes[node_id].is_word;
            };
            if b == b'.' {
                for &child in &nodes[node_id].children {
                    if child != NONE && dfs(nodes, child, rest) {
                        return true;
                    }
                }
                false
            } else if b.is_ascii_lowercase() {
                let child = nodes[node_id].children[(b - b'a') as usize];
                child != NONE && dfs(nodes, child, rest)
            } else {
                false
            }
        }
        dfs(&self.nodes, 0, pattern.as_bytes())
    }
}
