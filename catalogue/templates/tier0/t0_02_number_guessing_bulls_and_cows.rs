//! Project 0.02: Number Guessing & Bulls-and-Cows Game.
//!
//! Pure-`std` guessing feedback (`Ordering`) and Bulls-and-Cows scorer with a
//! deterministic secret-code generator.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    /// Digits matching both value and position.
    pub bulls: usize,
    /// Digits present in the secret at a different position.
    pub cows: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuessError {
    LengthMismatch { expected: usize, got: usize },
    NonDigit,
}

/// Compare a numeric guess against a secret value using `std::cmp::Ordering`.
pub fn compare_guess(secret: u32, guess: u32) -> Ordering {
    let _ = (secret, guess);
    todo!()
}

/// Score a Bulls-and-Cows guess against a secret digit string.
/// Handles repeated digits accurately without double-counting.
pub fn score_bulls_and_cows(secret: &str, guess: &str) -> Result<Score, GuessError> {
    let _ = (secret, guess);
    todo!()
}

/// Generate a deterministic secret code of `len` digits using a seed.
pub fn generate_secret(seed: u64, len: usize, unique_digits: bool) -> String {
    let _ = (seed, len, unique_digits);
    todo!()
}

/// Run a scripted sequence of guesses up to `max_turns`.
/// Returns `Some(turn_number)` (1-based) if solved, or `None` if exhausted.
pub fn play_guesses(secret: &str, guesses: &[&str], max_turns: usize) -> Option<usize> {
    let _ = (secret, guesses, max_turns);
    todo!()
}
