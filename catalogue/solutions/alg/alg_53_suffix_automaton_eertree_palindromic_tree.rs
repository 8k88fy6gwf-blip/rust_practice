//! ALG-53: Suffix Automaton & Eertree Palindromic Tree.
//!
//! Pure-`std` implementations of the suffix automaton (minimal DFA for all
//! substrings, supporting distinct-substring counts, occurrence queries and
//! longest common substring) and the palindromic tree / eertree (all distinct
//! palindromic substrings with occurrence counts).

use std::collections::HashMap;

/// Suffix automaton over `char` symbols.
#[derive(Debug, Clone)]
pub struct SuffixAutomaton {
    next: Vec<HashMap<char, usize>>,
    link: Vec<usize>,
    len: Vec<usize>,
    occ: Vec<usize>,
    last: usize,
}

impl SuffixAutomaton {
    /// Build the suffix automaton for `text`.
    pub fn new(text: &str) -> Self {
        let mut sam = Self {
            next: vec![HashMap::new()],
            link: vec![0],
            len: vec![0],
            occ: vec![0],
            last: 0,
        };
        for c in text.chars() {
            sam.extend(c);
        }
        sam.propagate_occurrences();
        sam
    }

    fn extend(&mut self, c: char) {
        let cur = self.len.len();
        self.next.push(HashMap::new());
        self.len.push(self.len[self.last] + 1);
        self.link.push(0);
        self.occ.push(1);

        let mut p = self.last;
        let mut found: Option<(usize, usize)> = None;
        loop {
            if let Some(&q) = self.next[p].get(&c) {
                found = Some((p, q));
                break;
            }
            self.next[p].insert(c, cur);
            if p == 0 {
                break;
            }
            p = self.link[p];
        }

        match found {
            None => self.link[cur] = 0,
            Some((mut p, q)) => {
                if self.len[p] + 1 == self.len[q] {
                    self.link[cur] = q;
                } else {
                    let clone = self.len.len();
                    self.next.push(self.next[q].clone());
                    self.len.push(self.len[p] + 1);
                    self.link.push(self.link[q]);
                    self.occ.push(0);
                    while self.next[p].get(&c) == Some(&q) {
                        self.next[p].insert(c, clone);
                        if p == 0 {
                            break;
                        }
                        p = self.link[p];
                    }
                    self.link[q] = clone;
                    self.link[cur] = clone;
                }
            }
        }
        self.last = cur;
    }

    fn propagate_occurrences(&mut self) {
        let mut order: Vec<usize> = (0..self.len.len()).collect();
        order.sort_by(|&a, &b| self.len[b].cmp(&self.len[a]));
        for v in order {
            if v != 0 {
                let parent = self.link[v];
                self.occ[parent] += self.occ[v];
            }
        }
    }

    fn state_for(&self, pattern: &str) -> Option<usize> {
        let mut state = 0usize;
        for c in pattern.chars() {
            state = *self.next[state].get(&c)?;
        }
        Some(state)
    }

    /// Number of distinct non-empty substrings of the source text.
    pub fn distinct_substrings(&self) -> usize {
        (1..self.len.len())
            .map(|v| self.len[v] - self.len[self.link[v]])
            .sum()
    }

    /// Whether `pattern` occurs in the source text.
    pub fn contains(&self, pattern: &str) -> bool {
        !pattern.is_empty() && self.state_for(pattern).is_some()
    }

    /// Number of occurrences of `pattern` in the source text (0 if absent).
    pub fn occurrences(&self, pattern: &str) -> usize {
        if pattern.is_empty() {
            return 0;
        }
        self.state_for(pattern).map_or(0, |s| self.occ[s])
    }

    /// Length of the longest substring common to the source text and `other`.
    pub fn longest_common_substring(&self, other: &str) -> usize {
        let mut state = 0usize;
        let mut cur_len = 0usize;
        let mut best = 0usize;
        for c in other.chars() {
            while state != 0 && !self.next[state].contains_key(&c) {
                state = self.link[state];
                cur_len = self.len[state];
            }
            if let Some(&next_state) = self.next[state].get(&c) {
                state = next_state;
                cur_len += 1;
            } else {
                state = 0;
                cur_len = 0;
            }
            best = best.max(cur_len);
        }
        best
    }
}

/// Eertree (palindromic tree) storing all distinct palindromic substrings.
#[derive(Debug, Clone)]
pub struct PalindromicTree {
    len: Vec<isize>,
    link: Vec<usize>,
    next: Vec<HashMap<char, usize>>,
    occ: Vec<usize>,
    last: usize,
}

impl PalindromicTree {
    /// Build the palindromic tree for `text`.
    pub fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut tree = Self {
            len: vec![-1, 0],
            link: vec![0, 0],
            next: vec![HashMap::new(), HashMap::new()],
            occ: vec![0, 0],
            last: 1,
        };
        for i in 0..chars.len() {
            tree.add_char(&chars, i);
        }
        tree.propagate_occurrences();
        tree
    }

    fn add_char(&mut self, s: &[char], i: usize) {
        let c = s[i];
        let mut cur = self.last;
        loop {
            let idx = i as isize - 1 - self.len[cur];
            if idx >= 0 && s[idx as usize] == c {
                break;
            }
            cur = self.link[cur];
        }
        if let Some(&existing) = self.next[cur].get(&c) {
            self.last = existing;
            self.occ[existing] += 1;
            return;
        }
        let node = self.len.len();
        let new_len = self.len[cur] + 2;
        self.len.push(new_len);
        self.link.push(0);
        self.next.push(HashMap::new());
        self.occ.push(1);
        if new_len == 1 {
            self.link[node] = 1;
        } else {
            let mut p = self.link[cur];
            loop {
                let idx = i as isize - 1 - self.len[p];
                if idx >= 0 && s[idx as usize] == c {
                    break;
                }
                p = self.link[p];
            }
            self.link[node] = self.next[p][&c];
        }
        self.next[cur].insert(c, node);
        self.last = node;
    }

    fn propagate_occurrences(&mut self) {
        let mut order: Vec<usize> = (2..self.len.len()).collect();
        order.sort_by(|&a, &b| self.len[b].cmp(&self.len[a]));
        for v in order {
            let parent = self.link[v];
            self.occ[parent] += self.occ[v];
        }
    }

    /// Number of distinct non-empty palindromic substrings.
    pub fn distinct_palindromes(&self) -> usize {
        self.len.len() - 2
    }

    /// Total number of palindromic substring occurrences (with multiplicity).
    pub fn total_palindrome_occurrences(&self) -> usize {
        self.occ[2..].iter().sum()
    }

    /// Length of the longest palindromic substring (0 for empty text).
    pub fn longest_palindrome_len(&self) -> usize {
        self.len[2..].iter().copied().max().unwrap_or(0).max(0) as usize
    }
}
