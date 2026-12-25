//! Project 0.08: Terminal Wordle / Hangman Clone.
//!
//! 5-letter Wordle feedback engine (handling duplicate letters properly),
//! remaining-letter tracking, and a stateful game struct implementing `Display`.

use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    Correct,
    Present,
    Absent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    InProgress,
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordleError {
    InvalidLength { expected: usize, got: usize },
    GameOver,
}

pub struct WordleGame {
    secret: [char; 5],
    max_attempts: usize,
    attempts: Vec<([char; 5], [CellState; 5])>,
    eliminated: HashSet<char>,
    status: GameStatus,
}

/// Evaluate a 5-letter guess against a 5-letter secret using Wordle duplicate rules.
/// Inputs are compared case-insensitively (ASCII).
pub fn evaluate_guess(secret: &str, guess: &str) -> Result<[CellState; 5], WordleError> {
    let _ = (secret, guess);
    todo!()
}

impl WordleGame {
    pub fn new(secret: &str, max_attempts: usize) -> Result<Self, WordleError> {
        let _ = (secret, max_attempts);
        todo!()
    }

    pub fn submit(&mut self, guess: &str) -> Result<[CellState; 5], WordleError> {
        let _ = guess;
        todo!()
    }

    pub fn status(&self) -> GameStatus {
        todo!()
    }

    pub fn attempts_used(&self) -> usize {
        todo!()
    }

    pub fn eliminated_letters(&self) -> &HashSet<char> {
        todo!()
    }
}

impl fmt::Display for WordleGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!()
    }
}
