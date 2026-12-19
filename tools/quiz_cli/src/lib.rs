//! Quiz/mock CLI runner for the Rust interview question bank and flashcards.
//!
//! Parses the repository's Markdown banks at compile time (embedded) or at
//! runtime via `load_from_dir` for editing while studying.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub source: String,
}

const QUESTIONS_MD: &str = include_str!("../../../interview/QUESTIONS.md");
const FLASHCARDS_MD: &str = include_str!("../../../leetcode/FLASHCARDS.md");

/// Parse `<details><summary>Q</summary>A</details>` cards from QUESTIONS.md.
pub fn parse_questions(md: &str) -> Vec<Card> {
    let mut cards = Vec::new();
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("<details><summary>") {
            let front = rest
                .split("</summary>")
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let mut answer = String::new();
            for ans_line in lines.by_ref() {
                if let Some(stripped) = ans_line.trim().strip_suffix("</details>") {
                    if !stripped.trim().is_empty() {
                        if !answer.is_empty() {
                            answer.push(' ');
                        }
                        answer.push_str(stripped.trim());
                    }
                    break;
                }
                let t = ans_line.trim();
                if !t.is_empty() {
                    if !answer.is_empty() {
                        answer.push(' ');
                    }
                    answer.push_str(t);
                }
            }
            if !front.is_empty() && !answer.is_empty() {
                cards.push(Card {
                    front,
                    back: answer,
                    source: "questions".to_string(),
                });
            }
        }
    }
    cards
}

/// Parse Markdown table rows `| front | back |` (skipping header/separator).
pub fn parse_cards(md: &str) -> Vec<Card> {
    let mut out = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || !trimmed.ends_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 {
            continue;
        }
        let front = cells[0];
        let back = cells[1];
        if front.is_empty()
            || back.is_empty()
            || front == "Front"
            || front.chars().all(|c| c == '-' || c == ':')
        {
            continue;
        }
        // Skip the repeated header rows in later sections if they use other names.
        if front.eq_ignore_ascii_case("question") || back.eq_ignore_ascii_case("answer") {
            continue;
        }
        out.push(Card {
            front: front.to_string(),
            back: back.to_string(),
            source: "cards".to_string(),
        });
    }
    out
}

pub fn embedded_questions() -> Vec<Card> {
    parse_questions(QUESTIONS_MD)
}

pub fn embedded_cards() -> Vec<Card> {
    parse_cards(FLASHCARDS_MD)
}

/// Load banks from a directory (e.g., repo root) instead of the embedded copies.
pub fn load_from_dir(root: &Path) -> std::io::Result<(Vec<Card>, Vec<Card>)> {
    let q = std::fs::read_to_string(root.join("interview/QUESTIONS.md"))?;
    let c = std::fs::read_to_string(root.join("leetcode/FLASHCARDS.md"))?;
    Ok((parse_questions(&q), parse_cards(&c)))
}

pub fn combine(questions: &[Card], cards: &[Card], source: &str) -> Vec<Card> {
    match source {
        "questions" => questions.to_vec(),
        "cards" => cards.to_vec(),
        _ => {
            let mut all = questions.to_vec();
            all.extend_from_slice(cards);
            all
        }
    }
}

/// Deterministic Fisher-Yates shuffle with a small xorshift PRNG (no crates).
pub fn shuffle(cards: &mut [Card], seed: u64) {
    let mut state = if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed
    };
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for i in (1..cards.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        cards.swap(i, j);
    }
}

pub fn build_session(source: &str, count: usize, seed: u64) -> Vec<Card> {
    let mut all = combine(&embedded_questions(), &embedded_cards(), source);
    if seed != 0 {
        shuffle(&mut all, seed);
    }
    if count > 0 && count < all.len() {
        all.truncate(count);
    }
    all
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub correct: usize,
    pub total: usize,
    pub missed: Vec<String>,
}

impl Score {
    pub fn record(&mut self, card: &Card, correct: bool) {
        self.total += 1;
        if correct {
            self.correct += 1;
        } else {
            self.missed.push(card.front.clone());
        }
    }

    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            100.0 * self.correct as f64 / self.total as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_bank_parses_all_cards() {
        let q = embedded_questions();
        assert!(q.len() >= 60, "parsed only {}", q.len());
        assert!(q.iter().all(|c| !c.front.is_empty() && !c.back.is_empty()));
        assert!(q.iter().any(|c| c.front.contains("ownership")));
    }

    #[test]
    fn flashcard_bank_parses() {
        let cards = embedded_cards();
        assert!(cards.len() > 50, "parsed only {}", cards.len());
        assert!(cards.iter().any(|c| c.front.contains("Ownership")));
        assert!(cards.iter().all(|c| !c.back.is_empty()));
    }

    #[test]
    fn shuffle_is_deterministic_for_seed() {
        let mut a = embedded_cards();
        let mut b = embedded_cards();
        shuffle(&mut a, 42);
        shuffle(&mut b, 42);
        let fa: Vec<_> = a.iter().map(|c| c.front.clone()).collect();
        let fb: Vec<_> = b.iter().map(|c| c.front.clone()).collect();
        assert_eq!(fa, fb);
    }

    #[test]
    fn build_session_respects_count_and_source() {
        let q = build_session("questions", 5, 1);
        assert_eq!(q.len(), 5);
        assert!(q.iter().all(|c| c.source == "questions"));
        let c = build_session("cards", 0, 0);
        assert!(c.iter().all(|x| x.source == "cards"));
        let all = build_session("all", 0, 0);
        assert_eq!(
            all.len(),
            embedded_questions().len() + embedded_cards().len()
        );
    }

    #[test]
    fn score_tracks_missed() {
        let card = Card {
            front: "Q".into(),
            back: "A".into(),
            source: "cards".into(),
        };
        let mut s = Score::default();
        s.record(&card, false);
        s.record(&card, true);
        assert_eq!(s.correct, 1);
        assert_eq!(s.total, 2);
        assert_eq!(s.missed, vec!["Q".to_string()]);
        assert_eq!(s.percent(), 50.0);
    }
}
