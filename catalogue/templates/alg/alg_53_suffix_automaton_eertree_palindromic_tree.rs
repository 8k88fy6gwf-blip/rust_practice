//! ALG-53: Suffix Automaton & Eertree Palindromic Tree.
//!
//! Pure-`std` suffix automaton (minimal DFA for all substrings) and palindromic
//! tree (eertree) for distinct/occurring palindromic substrings.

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
        let _ = text;
        todo!()
    }

    /// Number of distinct non-empty substrings of the source text.
    pub fn distinct_substrings(&self) -> usize {
        todo!()
    }

    /// Whether `pattern` occurs in the source text.
    pub fn contains(&self, pattern: &str) -> bool {
        let _ = pattern;
        todo!()
    }

    /// Number of occurrences of `pattern` in the source text (0 if absent).
    pub fn occurrences(&self, pattern: &str) -> usize {
        let _ = pattern;
        todo!()
    }

    /// Length of the longest substring common to the source text and `other`.
    pub fn longest_common_substring(&self, other: &str) -> usize {
        let _ = other;
        todo!()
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
        let _ = text;
        todo!()
    }

    /// Number of distinct non-empty palindromic substrings.
    pub fn distinct_palindromes(&self) -> usize {
        todo!()
    }

    /// Total number of palindromic substring occurrences (with multiplicity).
    pub fn total_palindrome_occurrences(&self) -> usize {
        todo!()
    }

    /// Length of the longest palindromic substring (0 for empty text).
    pub fn longest_palindrome_len(&self) -> usize {
        todo!()
    }
}
