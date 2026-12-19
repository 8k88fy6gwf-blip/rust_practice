//! Testable state machine for the interactive TUI quiz session.

use crate::{Card, Score};

/// Which screen/phase the session is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Showing the question/front side; answer hidden.
    Question,
    /// Answer revealed; quiz mode awaits self-grade, exam mode awaits next.
    Revealed,
    /// Session finished; summary screen.
    Summary,
}

/// User actions decoded from key events by the terminal loop (or tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Reveal,
    Correct,
    Wrong,
    Next,
    ScrollUp,
    ScrollDown,
    PageUp,
    PageDown,
    ToggleHelp,
    Cancel,
    Quit,
    Restart,
}

/// Quiz/flashcard session state (all UI-independent and unit-testable).
#[derive(Debug, Clone)]
pub struct QuizApp {
    cards: Vec<Card>,
    index: usize,
    phase: Phase,
    score: Score,
    exam: bool,
    scroll: u16,
    help_visible: bool,
    quit: bool,
}

impl QuizApp {
    pub fn new(cards: Vec<Card>, exam: bool) -> Self {
        let phase = if cards.is_empty() {
            Phase::Summary
        } else {
            Phase::Question
        };
        Self {
            cards,
            index: 0,
            phase,
            score: Score::default(),
            exam,
            scroll: 0,
            help_visible: false,
            quit: false,
        }
    }

    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn score(&self) -> &Score {
        &self.score
    }

    pub fn is_exam(&self) -> bool {
        self.exam
    }

    pub fn scroll(&self) -> u16 {
        self.scroll
    }

    pub fn help_visible(&self) -> bool {
        self.help_visible
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn current(&self) -> Option<&Card> {
        self.cards.get(self.index)
    }

    /// Progress in `[0, 1]` for the gauge; completed cards / total.
    pub fn progress_ratio(&self) -> f64 {
        if self.cards.is_empty() || self.phase == Phase::Summary {
            1.0
        } else {
            self.index as f64 / self.cards.len() as f64
        }
    }

    /// Number of cards fully handled so far (graded in quiz mode; revealed in exam).
    pub fn completed_count(&self) -> usize {
        match self.phase {
            Phase::Summary => self.cards.len(),
            _ => self.index,
        }
    }

    /// Apply a decoded action to the state machine.
    pub fn apply(&mut self, action: Action) {
        if self.cards.is_empty() {
            if matches!(action, Action::Quit) {
                self.quit = true;
            }
            return;
        }
        if self.help_visible {
            match action {
                Action::Quit => self.quit = true,
                Action::ToggleHelp | Action::Cancel | Action::Reveal | Action::Next => {
                    self.help_visible = false;
                }
                _ => {}
            }
            return;
        }
        match action {
            Action::ToggleHelp => self.help_visible = true,
            Action::Quit => self.quit = true,
            Action::ScrollUp => self.scroll = self.scroll.saturating_sub(1),
            Action::ScrollDown => {
                self.scroll = self.scroll.saturating_add(1).min(self.max_scroll())
            }
            Action::PageUp => self.scroll = self.scroll.saturating_sub(8),
            Action::PageDown => self.scroll = self.scroll.saturating_add(8).min(self.max_scroll()),
            Action::Restart => self.restart(),
            Action::Reveal | Action::Next => match self.phase {
                Phase::Question => {
                    self.phase = Phase::Revealed;
                    self.scroll = 0;
                }
                Phase::Revealed if self.exam => self.advance(),
                _ => {}
            },
            Action::Correct => {
                if self.phase == Phase::Revealed && !self.exam {
                    if let Some(card) = self.cards.get(self.index).cloned() {
                        self.score.record(&card, true);
                    }
                    self.advance();
                }
            }
            Action::Wrong => {
                if self.phase == Phase::Revealed && !self.exam {
                    if let Some(card) = self.cards.get(self.index).cloned() {
                        self.score.record(&card, false);
                    }
                    self.advance();
                }
            }
            Action::Cancel => {}
        }
    }

    fn advance(&mut self) {
        if self.index + 1 < self.cards.len() {
            self.index += 1;
            self.phase = Phase::Question;
            self.scroll = 0;
        } else {
            self.phase = Phase::Summary;
            self.scroll = 0;
        }
    }

    fn restart(&mut self) {
        self.index = 0;
        self.phase = if self.cards.is_empty() {
            Phase::Summary
        } else {
            Phase::Question
        };
        self.score = Score::default();
        self.scroll = 0;
        self.help_visible = false;
    }

    /// Approximate maximum useful scroll offset for the current screen content.
    fn max_scroll(&self) -> u16 {
        let text_len = match self.phase {
            Phase::Question => self.current().map_or(0, |c| c.front.len()),
            Phase::Revealed => self
                .current()
                .map_or(0, |c| c.front.len() + c.back.len() + 32),
            Phase::Summary => self.score.missed.iter().map(|m| m.len() + 4).sum::<usize>() + 64,
        };
        let approx_lines = text_len / 60 + 1;
        approx_lines.saturating_sub(5).min(200) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards() -> Vec<Card> {
        vec![
            Card {
                front: "Q1".into(),
                back: "A1".into(),
                source: "cards".into(),
            },
            Card {
                front: "Q2".into(),
                back: "A2".into(),
                source: "cards".into(),
            },
        ]
    }

    #[test]
    fn initial_and_reveal_flow() {
        let mut app = QuizApp::new(cards(), false);
        assert_eq!(app.phase(), Phase::Question);
        assert_eq!(app.index(), 0);
        assert_eq!(app.current().unwrap().front, "Q1");
        assert_eq!(app.progress_ratio(), 0.0);
        app.apply(Action::Correct); // ignored before reveal
        assert_eq!(app.score().total, 0);
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Reveal); // ignored in quiz revealed
        assert_eq!(app.phase(), Phase::Revealed);
    }

    #[test]
    fn quiz_scoring_advances_to_summary() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::Reveal);
        app.apply(Action::Correct);
        assert_eq!(app.score().correct, 1);
        assert_eq!(app.score().total, 1);
        assert_eq!(app.index(), 1);
        assert_eq!(app.phase(), Phase::Question);
        assert!((app.progress_ratio() - 0.5).abs() < 1e-9);

        app.apply(Action::Reveal);
        app.apply(Action::Wrong);
        assert_eq!(app.score().correct, 1);
        assert_eq!(app.score().total, 2);
        assert_eq!(app.phase(), Phase::Summary);
        assert_eq!(app.score().missed, vec!["Q2".to_string()]);
        assert_eq!(app.progress_ratio(), 1.0);
        assert_eq!(app.completed_count(), 2);
    }

    #[test]
    fn exam_mode_advances_without_scoring() {
        let mut app = QuizApp::new(cards(), true);
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Correct); // ignored in exam
        app.apply(Action::Wrong); // ignored in exam
        assert_eq!(app.score().total, 0);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Next);
        assert_eq!(app.index(), 1);
        assert_eq!(app.phase(), Phase::Question);
        app.apply(Action::Reveal);
        app.apply(Action::Next);
        assert_eq!(app.phase(), Phase::Summary);
        assert_eq!(app.score().total, 0);
    }

    #[test]
    fn help_overlay_blocks_actions_and_closes() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleHelp);
        assert!(app.help_visible());
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Question);
        assert!(!app.help_visible()); // Reveal closes help for convenience
        app.apply(Action::ToggleHelp);
        app.apply(Action::Cancel);
        assert!(!app.help_visible());
        app.apply(Action::ToggleHelp);
        app.apply(Action::Quit);
        assert!(app.should_quit());
    }

    #[test]
    fn scroll_is_clamped() {
        let long = vec![Card {
            front: "Q".repeat(400),
            back: "A".repeat(2400),
            source: "cards".into(),
        }];
        let mut app = QuizApp::new(long, false);
        app.apply(Action::ScrollUp);
        assert_eq!(app.scroll(), 0);
        app.apply(Action::Reveal);
        for _ in 0..1000 {
            app.apply(Action::ScrollDown);
        }
        let max = app.scroll();
        assert!(max > 0 && max <= 200, "max={max}");
        app.apply(Action::PageUp);
        assert!(app.scroll() < max);
        for _ in 0..1000 {
            app.apply(Action::PageDown);
        }
        assert_eq!(app.scroll(), max);
    }

    #[test]
    fn restart_resets_session_after_summary() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::Reveal);
        app.apply(Action::Wrong);
        app.apply(Action::Reveal);
        app.apply(Action::Correct);
        assert_eq!(app.phase(), Phase::Summary);
        app.apply(Action::Restart);
        assert_eq!(app.phase(), Phase::Question);
        assert_eq!(app.index(), 0);
        assert_eq!(app.score().total, 0);
        assert!(app.score().missed.is_empty());
    }

    #[test]
    fn empty_cards_is_safe() {
        let mut app = QuizApp::new(Vec::new(), false);
        assert_eq!(app.phase(), Phase::Summary);
        assert!(app.current().is_none());
        app.apply(Action::Reveal);
        app.apply(Action::Correct);
        app.apply(Action::Quit);
        assert!(app.should_quit());
    }
}
