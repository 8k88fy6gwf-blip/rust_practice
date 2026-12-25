//! Persistent per-card study progress with a lightweight spaced-repetition
//! scheduler (Again/Hard/Good/Easy → ease + interval + due date).
//!
//! Stored as JSON keyed by a stable FNV-1a hash of `(source, front)` so progress
//! survives reshuffling and deck reordering.

use crate::app::Rating;
use crate::Card;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

pub const SECS_PER_DAY: u64 = 86_400;
const DEFAULT_EASE: f32 = 2.5;
const MIN_EASE: f32 = 1.3;
const MAX_EASE: f32 = 2.8;
const MAX_INTERVAL_DAYS: u32 = 3_650;

fn default_version() -> u32 {
    1
}

fn default_ease() -> f32 {
    DEFAULT_EASE
}

/// Persistent review state for one card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardProgress {
    #[serde(default)]
    pub seen: u32,
    #[serde(default)]
    pub correct: u32,
    #[serde(default)]
    pub again: u32,
    #[serde(default)]
    pub hard: u32,
    #[serde(default)]
    pub good: u32,
    #[serde(default)]
    pub easy: u32,
    #[serde(default = "default_ease")]
    pub ease: f32,
    #[serde(default)]
    pub interval_days: u32,
    #[serde(default)]
    pub due_unix: u64,
    #[serde(default)]
    pub last_seen_unix: u64,
    #[serde(default)]
    pub last_rating: Option<String>,
}

impl Default for CardProgress {
    fn default() -> Self {
        Self {
            seen: 0,
            correct: 0,
            again: 0,
            hard: 0,
            good: 0,
            easy: 0,
            ease: DEFAULT_EASE,
            interval_days: 0,
            due_unix: 0,
            last_seen_unix: 0,
            last_rating: None,
        }
    }
}

impl CardProgress {
    /// Accuracy over all reviews (0.0 if unseen).
    pub fn accuracy(&self) -> f64 {
        if self.seen == 0 {
            0.0
        } else {
            f64::from(self.correct) / f64::from(self.seen)
        }
    }

    /// Failed-recall count (`Again` + `Hard`).
    pub fn shaky(&self) -> u32 {
        self.again.saturating_add(self.hard)
    }
}

/// JSON-backed progress for all cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressStore {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub cards: BTreeMap<String, CardProgress>,
    #[serde(default)]
    pub read_articles: BTreeSet<String>,
}

impl Default for ProgressStore {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Schedule {
    interval_days: u32,
    ease: f32,
}

fn effective_ease(ease: f32) -> f32 {
    if ease.is_finite() {
        ease.clamp(MIN_EASE, MAX_EASE)
    } else {
        DEFAULT_EASE
    }
}

/// SM-2-inspired scheduling used both for previews and recording.
fn schedule(interval_days: u32, ease: f32, rating: Rating) -> Schedule {
    let ease = effective_ease(ease);
    let interval = match rating {
        Rating::Again => 1,
        Rating::Hard => {
            if interval_days == 0 {
                2
            } else {
                ((f64::from(interval_days) * 1.2).ceil() as u32)
                    .max(interval_days.saturating_add(1))
            }
        }
        Rating::Good => {
            if interval_days == 0 {
                3
            } else {
                ((f64::from(interval_days) * f64::from(ease)).ceil() as u32)
                    .max(interval_days.saturating_add(1))
            }
        }
        Rating::Easy => {
            if interval_days == 0 {
                7
            } else {
                ((f64::from(interval_days) * f64::from(ease) * 1.3).ceil() as u32)
                    .max(interval_days.saturating_add(1))
            }
        }
    };
    let next_ease = match rating {
        Rating::Again => (ease - 0.2).max(MIN_EASE),
        Rating::Hard => (ease - 0.15).max(MIN_EASE),
        Rating::Good => ease,
        Rating::Easy => (ease + 0.15).min(MAX_EASE),
    };
    Schedule {
        interval_days: interval.clamp(1, MAX_INTERVAL_DAYS),
        ease: next_ease,
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

impl ProgressStore {
    pub fn new() -> Self {
        Self {
            version: default_version(),
            cards: BTreeMap::new(),
            read_articles: BTreeSet::new(),
        }
    }

    pub fn is_article_read(&self, id: &str) -> bool {
        self.read_articles.contains(id)
    }

    /// Toggle read status for a primer/article; returns `true` if now marked read.
    pub fn toggle_article_read(&mut self, id: &str) -> bool {
        if self.read_articles.contains(id) {
            self.read_articles.remove(id);
            false
        } else {
            self.read_articles.insert(id.to_string());
            true
        }
    }

    pub fn read_article_count(&self) -> usize {
        self.read_articles.len()
    }

    /// Stable key for a card based on `(source, front)` (reorder/reshuffle safe).
    pub fn key_for_card(card: &Card) -> String {
        let mut bytes = Vec::with_capacity(card.source.len() + card.front.len() + 1);
        bytes.extend_from_slice(card.source.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(card.front.as_bytes());
        format!("{:016x}", fnv1a64(&bytes))
    }

    pub fn get(&self, key: &str) -> Option<&CardProgress> {
        self.cards.get(key)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        serde_json::from_str(&text).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid progress file: {e}"),
            )
        })
    }

    /// Load progress, returning an empty store if the file is missing or unreadable.
    pub fn load_or_default(path: &Path) -> Self {
        Self::load(path).unwrap_or_default()
    }

    /// Atomically write progress as pretty JSON (creates parent directories).
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Days until the card would next be due if graded `rating` now.
    pub fn preview_days(&self, key: &str, rating: Rating) -> u32 {
        let (interval, ease) = self
            .cards
            .get(key)
            .map(|p| (p.interval_days, p.ease))
            .unwrap_or((0, DEFAULT_EASE));
        schedule(interval, ease, rating).interval_days
    }

    /// Record a review and update ease, interval, and due timestamp.
    pub fn record(&mut self, key: &str, rating: Rating, now_unix: u64) -> CardProgress {
        let entry = self.cards.entry(key.to_string()).or_default();
        let next = schedule(entry.interval_days, entry.ease, rating);
        entry.seen = entry.seen.saturating_add(1);
        if rating.is_correct() {
            entry.correct = entry.correct.saturating_add(1);
        }
        match rating {
            Rating::Again => entry.again = entry.again.saturating_add(1),
            Rating::Hard => entry.hard = entry.hard.saturating_add(1),
            Rating::Good => entry.good = entry.good.saturating_add(1),
            Rating::Easy => entry.easy = entry.easy.saturating_add(1),
        }
        entry.ease = next.ease;
        entry.interval_days = next.interval_days;
        entry.due_unix = now_unix.saturating_add(u64::from(next.interval_days) * SECS_PER_DAY);
        entry.last_seen_unix = now_unix;
        entry.last_rating = Some(rating.label().to_string());
        entry.clone()
    }

    /// True only for previously-seen cards whose due time has arrived.
    pub fn is_due(&self, key: &str, now_unix: u64) -> bool {
        self.cards
            .get(key)
            .is_some_and(|p| p.seen > 0 && p.due_unix <= now_unix)
    }

    /// Cards from `cards` that are due for review (seen before, due ≤ now).
    pub fn due_cards<'a>(&self, cards: &'a [Card], now_unix: u64) -> Vec<&'a Card> {
        cards
            .iter()
            .filter(|c| self.is_due(&Self::key_for_card(c), now_unix))
            .collect()
    }

    /// Seen cards ordered weakest-first by accuracy, then shaky count, then title.
    pub fn weakest_cards<'a>(&self, cards: &'a [Card]) -> Vec<&'a Card> {
        let mut scored: Vec<(&Card, &CardProgress)> = cards
            .iter()
            .filter_map(|c| {
                self.cards
                    .get(&Self::key_for_card(c))
                    .filter(|p| p.seen > 0)
                    .map(|p| (c, p))
            })
            .collect();
        scored.sort_by(|(ca, pa), (cb, pb)| {
            pa.accuracy()
                .total_cmp(&pb.accuracy())
                .then_with(|| pb.shaky().cmp(&pa.shaky()))
                .then_with(|| pb.seen.cmp(&pa.seen))
                .then_with(|| ca.front.cmp(&cb.front))
                .then_with(|| ca.source.cmp(&cb.source))
        });
        scored.into_iter().map(|(c, _)| c).collect()
    }

    pub fn due_count(&self, cards: &[Card], now_unix: u64) -> usize {
        self.due_cards(cards, now_unix).len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(source: &str, front: &str) -> Card {
        Card {
            front: front.to_string(),
            back: "answer".to_string(),
            source: source.to_string(),
        }
    }

    #[test]
    fn scheduling_thresholds_and_ease_bounds() {
        let mut store = ProgressStore::new();
        let key = "k";
        assert_eq!(store.preview_days(key, Rating::Again), 1);
        assert_eq!(store.preview_days(key, Rating::Hard), 2);
        assert_eq!(store.preview_days(key, Rating::Good), 3);
        assert_eq!(store.preview_days(key, Rating::Easy), 7);

        // Easy grows ease to cap, interval multiplies.
        for _ in 0..20 {
            store.record(key, Rating::Easy, 0);
        }
        let p = store.get(key).unwrap();
        assert!((p.ease - MAX_EASE).abs() < 1e-5);
        assert!(p.interval_days > 7);

        // Again resets interval to 1 day and lowers ease toward floor.
        for _ in 0..30 {
            store.record(key, Rating::Again, 1000);
        }
        let p = store.get(key).unwrap();
        assert_eq!(p.interval_days, 1);
        assert!((p.ease - MIN_EASE).abs() < 1e-5);
        assert_eq!(store.preview_days(key, Rating::Good), 2); // ceil(1 * 1.3)

        // Hard on an existing interval lengthens at least by 1.
        let mut s2 = ProgressStore::new();
        s2.record("x", Rating::Good, 0); // 3d
        s2.record("x", Rating::Hard, 0); // ceil(3*1.2)=4
        assert_eq!(s2.get("x").unwrap().interval_days, 4);
        assert_eq!(s2.get("x").unwrap().shaky(), 1);
    }

    #[test]
    fn record_tracks_counts_due_and_accuracy() {
        let mut store = ProgressStore::new();
        let day = SECS_PER_DAY;
        let p = store.record("card", Rating::Good, 1_000);
        assert_eq!(p.seen, 1);
        assert_eq!(p.correct, 1);
        assert_eq!(p.good, 1);
        assert_eq!(p.interval_days, 3);
        assert_eq!(p.due_unix, 1_000 + 3 * day);
        assert_eq!(p.last_rating.as_deref(), Some("Good"));
        assert_eq!(p.accuracy(), 1.0);
        assert!(p.last_seen_unix == 1_000);

        assert!(!store.is_due("card", 1_000 + 3 * day - 1));
        assert!(store.is_due("card", 1_000 + 3 * day));
        assert!(!store.is_due("missing", u64::MAX));

        let p = store.record("card", Rating::Again, 1_000 + 3 * day);
        assert_eq!(p.seen, 2);
        assert_eq!(p.correct, 1);
        assert_eq!(p.again, 1);
        assert_eq!(p.accuracy(), 0.5);
        assert_eq!(p.interval_days, 1);
    }

    #[test]
    fn due_and_weakest_filtering() {
        let cards = vec![
            card("questions", "Strong card"),
            card("questions", "Shaky card"),
            card("questions", "Unseen card"),
        ];
        let mut store = ProgressStore::new();
        let now = 100 * SECS_PER_DAY;
        store.record(&ProgressStore::key_for_card(&cards[0]), Rating::Easy, 0);
        store.record(&ProgressStore::key_for_card(&cards[1]), Rating::Again, 0);

        // Both seen cards became due long before `now`; unseen is never due.
        let due = store.due_cards(&cards, now);
        assert_eq!(due.len(), 2);
        assert!(due.iter().all(|c| c.front != "Unseen card"));
        assert_eq!(store.due_count(&cards, now), 2);
        assert_eq!(store.due_count(&cards, 0), 0);

        let weak = store.weakest_cards(&cards);
        assert_eq!(weak.len(), 2);
        assert_eq!(weak[0].front, "Shaky card");
        assert_eq!(weak[1].front, "Strong card");
    }

    #[test]
    fn card_keys_are_stable_and_distinct() {
        let a = card("questions", "Q");
        let b = card("questions", "Q");
        let c = card("cards", "Q");
        let d = card("questions", "Q2");
        assert_eq!(
            ProgressStore::key_for_card(&a),
            ProgressStore::key_for_card(&b)
        );
        assert_ne!(
            ProgressStore::key_for_card(&a),
            ProgressStore::key_for_card(&c)
        );
        assert_ne!(
            ProgressStore::key_for_card(&a),
            ProgressStore::key_for_card(&d)
        );
        assert_eq!(ProgressStore::key_for_card(&a).len(), 16);
    }

    #[test]
    fn save_load_roundtrip_and_corruption_handling() {
        let dir = std::env::temp_dir().join(format!(
            "quiz_cli_progress_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let path = dir.join("nested").join("progress.json");
        let mut store = ProgressStore::new();
        store.record("abc", Rating::Hard, 42);
        store.save(&path).unwrap();
        let loaded = ProgressStore::load(&path).unwrap();
        assert_eq!(loaded, store);
        assert_eq!(loaded.get("abc").unwrap().hard, 1);

        // Missing file falls back to default.
        let missing = dir.join("missing.json");
        assert_eq!(
            ProgressStore::load_or_default(&missing),
            ProgressStore::new()
        );

        // Corrupt file: load errors, load_or_default returns empty.
        let bad = dir.join("bad.json");
        std::fs::write(&bad, "{not valid json").unwrap();
        assert!(ProgressStore::load(&bad).is_err());
        assert_eq!(ProgressStore::load_or_default(&bad), ProgressStore::new());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_articles_toggle_and_legacy_json_compat() {
        let mut store = ProgressStore::new();
        assert!(!store.is_article_read("primer-puzzles-games"));
        assert!(store.toggle_article_read("primer-puzzles-games"));
        assert_eq!(store.read_article_count(), 1);
        assert!(store.is_article_read("primer-puzzles-games"));
        assert!(!store.toggle_article_read("primer-puzzles-games"));
        assert_eq!(store.read_article_count(), 0);

        // Old progress.json files without read_articles still deserialize cleanly.
        let legacy: ProgressStore = serde_json::from_str(r#"{"version":1,"cards":{}}"#).unwrap();
        assert_eq!(legacy.read_article_count(), 0);
    }
}
