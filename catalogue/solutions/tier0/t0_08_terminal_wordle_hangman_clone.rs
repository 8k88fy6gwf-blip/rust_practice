//! Project 0.08: Terminal Wordle / Hangman Clone — Reference Solution.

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

fn to_five_chars(word: &str) -> Result<[char; 5], WordleError> {
    let chars: Vec<char> = word.chars().map(|c| c.to_ascii_lowercase()).collect();
    if chars.len() != 5 {
        return Err(WordleError::InvalidLength {
            expected: 5,
            got: chars.len(),
        });
    }
    Ok([chars[0], chars[1], chars[2], chars[3], chars[4]])
}

fn evaluate_arrays(secret: &[char; 5], guess: &[char; 5]) -> [CellState; 5] {
    let mut result = [CellState::Absent; 5];
    let mut remaining = [0u8; 5];
    for i in 0..5 {
        if guess[i] == secret[i] {
            result[i] = CellState::Correct;
        } else {
            remaining[i] = 1;
        }
    }
    for i in 0..5 {
        if result[i] == CellState::Correct {
            continue;
        }
        for j in 0..5 {
            if remaining[j] == 1 && guess[i] == secret[j] {
                result[i] = CellState::Present;
                remaining[j] = 0;
                break;
            }
        }
    }
    result
}

pub fn evaluate_guess(secret: &str, guess: &str) -> Result<[CellState; 5], WordleError> {
    let s = to_five_chars(secret)?;
    let g = to_five_chars(guess)?;
    Ok(evaluate_arrays(&s, &g))
}

impl WordleGame {
    pub fn new(secret: &str, max_attempts: usize) -> Result<Self, WordleError> {
        Ok(Self {
            secret: to_five_chars(secret)?,
            max_attempts,
            attempts: Vec::new(),
            eliminated: HashSet::new(),
            status: GameStatus::InProgress,
        })
    }

    pub fn submit(&mut self, guess: &str) -> Result<[CellState; 5], WordleError> {
        if self.status != GameStatus::InProgress {
            return Err(WordleError::GameOver);
        }
        let g = to_five_chars(guess)?;
        let feedback = evaluate_arrays(&self.secret, &g);

        for i in 0..5 {
            if feedback[i] == CellState::Absent && !self.secret.contains(&g[i]) {
                self.eliminated.insert(g[i]);
            }
        }
        self.attempts.push((g, feedback));
        if feedback.iter().all(|&c| c == CellState::Correct) {
            self.status = GameStatus::Won;
        } else if self.attempts.len() >= self.max_attempts {
            self.status = GameStatus::Lost;
        }
        Ok(feedback)
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    pub fn attempts_used(&self) -> usize {
        self.attempts.len()
    }

    pub fn eliminated_letters(&self) -> &HashSet<char> {
        &self.eliminated
    }
}

impl fmt::Display for WordleGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (word, states)) in self.attempts.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for (&ch, &st) in word.iter().zip(states.iter()) {
                let marker = match st {
                    CellState::Correct => 'G',
                    CellState::Present => 'Y',
                    CellState::Absent => '.',
                };
                write!(f, "{ch}({marker})")?;
            }
        }
        Ok(())
    }
}
