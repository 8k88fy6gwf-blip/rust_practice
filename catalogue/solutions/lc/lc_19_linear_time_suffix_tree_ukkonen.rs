//! LC-19: Palindromic Tree (Eertree).

use std::collections::HashMap;

struct EertreeNode {
    len: isize,
    link: usize,
    first_end: usize,
    count: usize,
    next: HashMap<u8, usize>,
}

pub struct Eertree {
    text: Vec<u8>,
    nodes: Vec<EertreeNode>,
    last: usize,
}

impl Default for Eertree {
    fn default() -> Self {
        Self::new()
    }
}

impl Eertree {
    pub fn new() -> Self {
        let odd_root = EertreeNode {
            len: -1,
            link: 0,
            first_end: 0,
            count: 0,
            next: HashMap::new(),
        };
        let even_root = EertreeNode {
            len: 0,
            link: 0,
            first_end: 0,
            count: 0,
            next: HashMap::new(),
        };
        Self {
            text: Vec::new(),
            nodes: vec![odd_root, even_root],
            last: 1,
        }
    }

    pub fn build(s: &[u8]) -> Self {
        let mut tree = Self::new();
        for &b in s {
            tree.push(b);
        }
        tree
    }

    fn find_link(&self, mut cur: usize, pos: usize, ch: u8) -> usize {
        loop {
            let len = self.nodes[cur].len;
            if len == -1 {
                return cur;
            }
            let len_u = len as usize;
            if pos > len_u && self.text[pos - len_u - 1] == ch {
                return cur;
            }
            cur = self.nodes[cur].link;
        }
    }

    pub fn push(&mut self, ch: u8) {
        let pos = self.text.len();
        self.text.push(ch);

        let cur = self.find_link(self.last, pos, ch);
        if let Some(&existing) = self.nodes[cur].next.get(&ch) {
            self.last = existing;
            self.nodes[existing].count += 1;
            return;
        }

        let new_len = self.nodes[cur].len + 2;
        let new_id = self.nodes.len();
        let new_link = if new_len == 1 {
            1
        } else {
            let link_parent = self.find_link(self.nodes[cur].link, pos, ch);
            *self.nodes[link_parent].next.get(&ch).unwrap()
        };

        self.nodes[cur].next.insert(ch, new_id);
        self.nodes.push(EertreeNode {
            len: new_len,
            link: new_link,
            first_end: pos,
            count: 1,
            next: HashMap::new(),
        });
        self.last = new_id;
    }

    pub fn distinct_count(&self) -> usize {
        self.nodes.len() - 2
    }

    pub fn longest_palindrome(&self) -> (usize, usize) {
        let mut best_start = 0usize;
        let mut best_len = 0usize;
        for node in &self.nodes[2..] {
            let len = node.len as usize;
            if len > best_len {
                best_len = len;
                best_start = node.first_end + 1 - len;
            }
        }
        (best_start, best_len)
    }

    pub fn total_occurrences(&self) -> usize {
        // Nodes are strictly longer than their suffix link? No, link is always an
        // earlier-created index for non-root nodes! Reverse iteration propagates correctly.
        let mut counts: Vec<usize> = self.nodes.iter().map(|n| n.count).collect();
        let mut total = 0usize;
        for i in (2..self.nodes.len()).rev() {
            total += counts[i];
            let link = self.nodes[i].link;
            counts[link] += counts[i];
        }
        total
    }
}
