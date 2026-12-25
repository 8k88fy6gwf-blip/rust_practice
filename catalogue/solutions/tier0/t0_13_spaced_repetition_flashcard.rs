//! Project 0.13: Spaced-Repetition Flashcard Quizzer — Reference Solution.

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
        Self {
            front: front.to_string(),
            back: back.to_string(),
            interval_days: 0,
            ease_factor: 2.5,
            repetitions: 0,
            due_day,
        }
    }

    pub fn review(&mut self, quality: Quality, today: u64) {
        match quality {
            Quality::Again => {
                self.repetitions = 0;
                self.interval_days = 1;
                self.ease_factor = (self.ease_factor - 0.2).max(1.3);
            }
            Quality::Hard => {
                self.repetitions += 1;
                self.interval_days = if self.interval_days <= 1 {
                    1
                } else {
                    ((self.interval_days as f32) * 1.2).round() as u32
                };
                self.ease_factor = (self.ease_factor - 0.15).max(1.3);
            }
            Quality::Good => {
                self.repetitions += 1;
                self.interval_days = match self.repetitions {
                    1 => 1,
                    2 => 6,
                    _ => ((self.interval_days as f32) * self.ease_factor).round() as u32,
                };
            }
            Quality::Easy => {
                self.repetitions += 1;
                self.ease_factor = (self.ease_factor + 0.15).min(3.5);
                self.interval_days = match self.repetitions {
                    1 => 4,
                    2 => 10,
                    _ => ((self.interval_days as f32) * self.ease_factor * 1.3).round() as u32,
                };
            }
        }
        self.due_day = today + self.interval_days as u64;
    }

    pub fn is_due(&self, today: u64) -> bool {
        self.due_day <= today
    }
}

pub fn due_cards(deck: &[Flashcard], today: u64) -> Vec<&Flashcard> {
    deck.iter().filter(|c| c.is_due(today)).collect()
}

fn escape_field(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', "\\p")
        .replace('\n', "\\n")
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('p') => out.push('|'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn encode_deck(deck: &[Flashcard]) -> String {
    let mut out = String::new();
    for card in deck {
        out.push_str(&format!(
            "{}|{}|{}|{:.2}|{}|{}\n",
            escape_field(&card.front),
            escape_field(&card.back),
            card.interval_days,
            card.ease_factor,
            card.repetitions,
            card.due_day
        ));
    }
    out
}

pub fn decode_deck(raw: &str) -> Result<Vec<Flashcard>, String> {
    let mut deck = Vec::new();
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 6 {
            return Err(format!("expected 6 fields, got {}", parts.len()));
        }
        let front = unescape_field(parts[0]);
        let back = unescape_field(parts[1]);
        let interval_days: u32 = parts[2].parse().map_err(|e| format!("interval: {e}"))?;
        let ease_factor: f32 = parts[3].parse().map_err(|e| format!("ease: {e}"))?;
        let repetitions: u32 = parts[4].parse().map_err(|e| format!("reps: {e}"))?;
        let due_day: u64 = parts[5].parse().map_err(|e| format!("due: {e}"))?;
        deck.push(Flashcard {
            front,
            back,
            interval_days,
            ease_factor,
            repetitions,
            due_day,
        });
    }
    Ok(deck)
}
