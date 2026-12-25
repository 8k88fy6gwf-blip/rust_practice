//! LC-19: Palindromic Tree (Eertree).
//!
//! Pure-`std` O(n) online Eertree indexing every distinct palindromic
//! substring of an arbitrary byte slice along with occurrence counts and
//! longest palindrome position.

use std::collections::HashMap;

#[allow(dead_code)]
struct EertreeNode {
    len: isize,
    link: usize,
    first_end: usize,
    count: usize,
    next: HashMap<u8, usize>,
}

/// Online Palindromic Tree (Eertree).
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
    /// Initialize an empty Eertree with the two sentinel roots (lengths `-1` and `0`).
    pub fn new() -> Self {
        let _ = EertreeNode {
            len: 0,
            link: 0,
            first_end: 0,
            count: 0,
            next: HashMap::new(),
        };
        todo!()
    }

    /// Construct an Eertree from byte slice `s`.
    pub fn build(s: &[u8]) -> Self {
        let _ = s;
        todo!()
    }

    /// Append one byte `ch` to the Eertree online in amortized O(1) time.
    pub fn push(&mut self, ch: u8) {
        let _ = (&mut self.text, &mut self.nodes, &mut self.last, ch);
        todo!()
    }

    /// Return the number of distinct non-empty palindromic substrings.
    pub fn distinct_count(&self) -> usize {
        todo!()
    }

    /// Return `(start, len)` of the longest palindromic substring seen so far.
    /// Returns `(0, 0)` if no bytes have been pushed.
    pub fn longest_palindrome(&self) -> (usize, usize) {
        todo!()
    }

    /// Return the total count (with multiplicity) of all non-empty palindromic
    /// substrings across the entire ingested text.
    pub fn total_occurrences(&self) -> usize {
        todo!()
    }
}
