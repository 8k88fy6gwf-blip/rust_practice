//! Project 12 — Regular Expression Engine (Thompson NFA)
//!
//! Compiles patterns with concatenation, alternation (`|`), `.`, `*`, `+`, `?`,
//! and grouping `(...)` into an arena-allocated NFA and matches in linear time
//! O(n * m) with no exponential backtracking.

/// Errors returned when compiling an invalid regular expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegexError {
    EmptyPattern,
    UnmatchedParen,
    UnexpectedQuantifier(char),
    EmptyBranch,
}

/// Compiled Thompson NFA regular expression (full-string anchored match).
#[derive(Debug, Clone)]
pub struct Regex {
    states: Vec<State>,
    start: usize,
}

#[derive(Debug, Clone)]
enum State {
    Char(char, usize),
    Any(usize),
    Split(usize, usize),
    Match,
}

impl Regex {
    /// Compiles `pattern` into a Thompson NFA.
    pub fn compile(pattern: &str) -> Result<Self, RegexError> {
        todo!("parse regex into postfix/AST, build NFA fragments, patch Accept state")
    }

    /// Returns `true` if `text` matches the entire pattern (anchored `^...$`).
    /// Runs in linear time in `text.len()` by tracking the active state set.
    pub fn is_match(&self, text: &str) -> bool {
        todo!("simulate NFA over text.chars() using epsilon closure")
    }
}
