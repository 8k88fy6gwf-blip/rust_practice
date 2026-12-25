//! Quiz/mock CLI runner for the Rust interview question bank and flashcards.
//!
//! Parses the repository's Markdown banks at compile time (embedded) or at
//! runtime via `load_from_dir` for editing while studying.

pub mod app;
pub mod articles;
pub mod catalogue;
pub mod markdown;
pub mod progress;
pub mod references;
pub mod report;
pub mod theme;
pub mod tui;

pub use app::{Action, Phase, QuizApp, Rating, StudyMode, WorkspaceView};
pub use articles::{Article, ARTICLE_CATEGORIES};
pub use catalogue::{CatalogueProject, TIER_ORDER};
pub use progress::{CardProgress, ProgressStore};
pub use references::{Reference, ReferenceCategory};
pub use theme::{ColorMode, Theme};

use std::path::Path;

#[derive(Debug, Clone)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub source: String,
}

const QUESTIONS_MD: &str = include_str!("../../../interview/QUESTIONS.md");
const FLASHCARDS_MD: &str = include_str!("../../../leetcode/FLASHCARDS.md");
const ROBOTICS_QUESTIONS_MD: &str = include_str!("../../../embedded/QUESTIONS.md");
const ROBOTICS_FLASHCARDS_MD: &str = include_str!("../../../embedded/FLASHCARDS.md");
const CATALOGUE_QUESTIONS_MD: &str = include_str!("../../../catalogue/QUESTIONS.md");
const CATALOGUE_FLASHCARDS_MD: &str = include_str!("../../../catalogue/FLASHCARDS.md");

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

/// Embedded Rust & robotics Q&A cards from `embedded/QUESTIONS.md`.
pub fn robotics_questions() -> Vec<Card> {
    let mut cards = parse_questions(ROBOTICS_QUESTIONS_MD);
    for card in &mut cards {
        card.source = "embedded-questions".to_string();
    }
    cards
}

/// Embedded Rust & robotics flashcards from `embedded/FLASHCARDS.md`.
pub fn robotics_cards() -> Vec<Card> {
    let mut cards = parse_cards(ROBOTICS_FLASHCARDS_MD);
    for card in &mut cards {
        card.source = "embedded-cards".to_string();
    }
    cards
}

/// 200-Project Master Catalogue Q&A cards from `catalogue/QUESTIONS.md`.
pub fn catalogue_questions() -> Vec<Card> {
    let mut cards = parse_questions(CATALOGUE_QUESTIONS_MD);
    for card in &mut cards {
        card.source = "catalogue-questions".to_string();
    }
    cards
}

/// 200-Project Master Catalogue flashcards from `catalogue/FLASHCARDS.md`.
pub fn catalogue_cards() -> Vec<Card> {
    let mut cards = parse_cards(CATALOGUE_FLASHCARDS_MD);
    for card in &mut cards {
        card.source = "catalogue-cards".to_string();
    }
    cards
}

/// Load banks from a directory (e.g., repo root) instead of the embedded copies.
pub fn load_from_dir(root: &Path) -> std::io::Result<(Vec<Card>, Vec<Card>)> {
    let q = std::fs::read_to_string(root.join("interview/QUESTIONS.md"))?;
    let c = std::fs::read_to_string(root.join("leetcode/FLASHCARDS.md"))?;
    Ok((parse_questions(&q), parse_cards(&c)))
}

/// Parse a custom/community Markdown deck containing either Q&A `<details>` cards,
/// table flashcards, or both. Card source tags become `custom:<name>`.
pub fn parse_custom_deck(md: &str, name: &str) -> Vec<Card> {
    let mut cards = parse_questions(md);
    cards.extend(parse_cards(md));
    let source = format!("custom:{name}");
    for card in &mut cards {
        card.source = source.clone();
    }
    cards
}

/// Load a custom Markdown deck from disk (Q&A blocks and/or table flashcards).
pub fn load_deck_file(path: &Path) -> std::io::Result<Vec<Card>> {
    let text = std::fs::read_to_string(path)?;
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("deck");
    Ok(parse_custom_deck(&text, name))
}

pub fn combine(questions: &[Card], cards: &[Card], source: &str) -> Vec<Card> {
    match source {
        "questions" | "rust-questions" => questions.to_vec(),
        "cards" | "rust-cards" => cards.to_vec(),
        "embedded-questions" | "robotics-questions" => robotics_questions(),
        "embedded-cards" | "robotics-cards" => robotics_cards(),
        "embedded" | "robotics" => {
            let mut all = robotics_questions();
            all.extend(robotics_cards());
            all
        }
        "catalogue-questions" | "projects-questions" => catalogue_questions(),
        "catalogue-cards" | "projects-cards" => catalogue_cards(),
        "catalogue" | "projects" => {
            let mut all = catalogue_questions();
            all.extend(catalogue_cards());
            all
        }
        _ => {
            let mut all = questions.to_vec();
            all.extend_from_slice(cards);
            all.extend(robotics_questions());
            all.extend(robotics_cards());
            all.extend(catalogue_questions());
            all.extend(catalogue_cards());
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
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
            embedded_questions().len()
                + embedded_cards().len()
                + robotics_questions().len()
                + robotics_cards().len()
                + catalogue_questions().len()
                + catalogue_cards().len()
        );
    }

    #[test]
    fn robotics_banks_parse_and_keep_sources() {
        let q = robotics_questions();
        assert!(q.len() >= 35, "parsed only {} robotics Q&A cards", q.len());
        assert!(q.iter().all(|c| c.source == "embedded-questions"));
        assert!(q.iter().any(|c| c.front.contains("no_std")));
        assert!(q.iter().all(|c| !c.back.is_empty()));

        let cards = robotics_cards();
        assert!(
            cards.len() >= 50,
            "parsed only {} robotics flashcards",
            cards.len()
        );
        assert!(cards.iter().all(|c| c.source == "embedded-cards"));
        assert!(cards.iter().any(|c| c.front.contains("Differential drive")));
        assert!(cards.iter().all(|c| !c.back.is_empty()));
    }

    #[test]
    fn build_session_supports_robotics_sources() {
        let q = build_session("embedded-questions", 0, 0);
        assert!(!q.is_empty());
        assert!(q.iter().all(|c| c.source == "embedded-questions"));
        let c = build_session("embedded-cards", 0, 0);
        assert!(!c.is_empty());
        assert!(c.iter().all(|x| x.source == "embedded-cards"));
        let both = build_session("embedded", 0, 0);
        assert_eq!(
            both.len(),
            robotics_questions().len() + robotics_cards().len()
        );
        assert!(both.iter().any(|x| x.source == "embedded-questions"));
        assert!(both.iter().any(|x| x.source == "embedded-cards"));
        let limited = build_session("embedded", 5, 42);
        assert_eq!(limited.len(), 5);
        // Alias accepted.
        let alias = build_session("robotics-questions", 0, 0);
        assert_eq!(alias.len(), robotics_questions().len());
    }

    #[test]
    fn catalogue_banks_parse_and_filter() {
        let q = catalogue_questions();
        assert!(q.len() >= 15, "parsed only {} catalogue Q&A", q.len());
        assert!(q.iter().all(|c| c.source == "catalogue-questions"));
        let c = catalogue_cards();
        assert!(c.len() >= 20, "parsed only {} catalogue cards", c.len());
        assert!(c.iter().all(|x| x.source == "catalogue-cards"));
        let both = build_session("catalogue", 0, 0);
        assert_eq!(both.len(), q.len() + c.len());
    }

    #[test]
    fn custom_deck_parses_questions_and_tables_with_source_tag() {
        let md = "## Custom\n\n<details><summary>Team question?</summary>\nTeam answer.\n</details>\n\n| Front | Back |\n|---|---|\n| Table Q | Table A |\n";
        let cards = parse_custom_deck(md, "study-group");
        assert_eq!(cards.len(), 2);
        assert!(cards.iter().all(|c| c.source == "custom:study-group"));
        assert!(cards.iter().any(|c| c.front == "Team question?"));
        assert!(cards.iter().any(|c| c.front == "Table Q"));
        assert!(parse_custom_deck("no cards here", "x").is_empty());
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
