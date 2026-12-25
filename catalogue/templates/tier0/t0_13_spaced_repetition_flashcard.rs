//! Project 0.13: Spaced-Repetition Flashcard Quizzer.
//!
//! Pure-`std` spaced-repetition scheduler (Leitner-inspired SM-2 intervals) and
//! simple deck serialization/deserialization without external crates.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Flashcard {
    pub front: String,
    pub back: String,
    pub interval_days: u32,
    pub ease_factor: f32,
    pub repetitions: u32,
    pub due_day: u64,
}

impl Flashcard {
    pub fn new(front: &str, back: &str, due_day: u64) -> Self {
        let _ = (front, back, due_day);
        todo!()
    }

    /// Reschedule this card given the recall `quality` and current day number.
    pub fn review(&mut self, quality: Quality, today: u64) {
        let _ = (quality, today);
        todo!()
    }

    pub fn is_due(&self, today: u64) -> bool {
        let _ = today;
        todo!()
    }
}

/// Return references to all cards due on or before `today`.
pub fn due_cards(deck: &[Flashcard], today: u64) -> Vec<&Flashcard> {
    let _ = (deck, today);
    todo!()
}

/// Serialize a deck to a compact line-oriented text format (escape `|` and `\n`).
pub fn encode_deck(deck: &[Flashcard]) -> String {
    let _ = deck;
    todo!()
}

/// Deserialize a deck produced by `encode_deck`.
pub fn decode_deck(raw: &str) -> Result<Vec<Flashcard>, String> {
    let _ = raw;
    todo!()
}
