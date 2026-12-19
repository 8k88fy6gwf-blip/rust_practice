//! Markdown session report generation for sharing/review with a study group.

use crate::app::{QuizApp, Rating};
use std::fmt::Write;

/// Render a Markdown study report summarizing the current app state.
pub fn render_report(app: &QuizApp) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Quiz Session Report\n");
    let _ = writeln!(out, "- **Source:** `{}`", app.source_label());
    let _ = writeln!(
        out,
        "- **Mode:** {}{}",
        app.mode().label(),
        if app.is_review_session() {
            " (review session)"
        } else {
            ""
        }
    );
    let _ = writeln!(out, "- **Duration:** {}", app.elapsed_formatted());
    let _ = writeln!(out, "- **Cards in session:** {}", app.cards().len());

    if app.is_exam() {
        let _ = writeln!(
            out,
            "- **Reviewed:** {} card(s) in exam/reading mode (no self-grading)",
            app.completed_count()
        );
    } else {
        let score = app.score();
        let _ = writeln!(
            out,
            "- **Score:** {}/{} ({:.1}%)",
            score.correct,
            score.total,
            score.percent()
        );
        let _ = writeln!(out, "- **Best streak:** {}", app.best_streak());
    }
    let _ = writeln!(out, "- **Review queue:** {} card(s)", app.review_count());
    let _ = writeln!(out, "- **Bookmarked:** {} card(s)", app.bookmark_count());

    if app.is_pair() {
        let _ = writeln!(out, "\n## Team Scores\n");
        let _ = writeln!(out, "| Team | Correct | Total | Accuracy |");
        let _ = writeln!(out, "|---|---|---|---|");
        for (i, team) in app.team_scores().iter().enumerate() {
            let name = if i == 0 { "Team A" } else { "Team B" };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {:.1}% |",
                name,
                team.correct,
                team.total,
                team.percent()
            );
        }
        let winner = match app.pair_winner() {
            Some(0) => "Team A",
            Some(1) => "Team B",
            _ => "Tie",
        };
        let _ = writeln!(out, "\n**Result:** {winner}");
    }

    let counts = app.rating_counts();
    let rated: u32 = counts.iter().sum();
    if rated > 0 {
        let _ = writeln!(out, "\n## Self-Assessment Breakdown\n");
        let _ = writeln!(out, "| Rating | Description | Count | Share |");
        let _ = writeln!(out, "|---|---|---|---|");
        for rating in Rating::ALL {
            let c = counts[rating.index()];
            let share = if rated > 0 {
                100.0 * f64::from(c) / f64::from(rated)
            } else {
                0.0
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {:.1}% |",
                rating.label(),
                rating.description(),
                c,
                share
            );
        }
    }

    let per_source = app.per_source_stats();
    if !per_source.is_empty() {
        let _ = writeln!(out, "\n## Accuracy by Source\n");
        let _ = writeln!(out, "| Source | Correct | Total | Accuracy |");
        let _ = writeln!(out, "|---|---|---|---|");
        for (source, correct, total) in per_source {
            let pct = if total > 0 {
                100.0 * f64::from(correct) / f64::from(total)
            } else {
                0.0
            };
            let _ = writeln!(out, "| `{source}` | {correct} | {total} | {pct:.1}% |");
        }
    }

    let missed = app.missed_indices();
    let _ = writeln!(out, "\n## Missed / Needs Review\n");
    if missed.is_empty() {
        let _ = writeln!(out, "None — every graded card was recalled correctly.");
    } else {
        for &i in &missed {
            if let Some(card) = app.cards().get(i) {
                let rating = app
                    .ratings()
                    .get(i)
                    .and_then(|r| *r)
                    .map(Rating::label)
                    .unwrap_or("unrated");
                let back = card.back.replace('\n', " ");
                let _ = writeln!(
                    out,
                    "- **[{rating}]** {} — {} _(source: `{}`)_",
                    card.front, back, card.source
                );
            }
        }
    }

    let bookmarked = app.bookmarked_indices();
    let _ = writeln!(out, "\n## Bookmarked Cards\n");
    if bookmarked.is_empty() {
        let _ = writeln!(out, "None.");
    } else {
        for i in bookmarked {
            if let Some(card) = app.cards().get(i) {
                let _ = writeln!(out, "- {} _(source: `{}`)_", card.front, card.source);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Action, StudyMode};
    use crate::Card;

    fn cards() -> Vec<Card> {
        vec![
            Card {
                front: "What is ownership?".into(),
                back: "Each value has one owner.".into(),
                source: "questions".into(),
            },
            Card {
                front: "What is PID windup?".into(),
                back: "Integral grows during saturation.".into(),
                source: "embedded-questions".into(),
            },
        ]
    }

    #[test]
    fn solo_report_contains_score_breakdown_and_missed() {
        let mut app = QuizApp::new(cards(), false);
        app.set_source_label("embedded-cards");
        app.set_elapsed(125);
        app.apply(Action::Reveal);
        app.apply(Action::ToggleBookmark);
        app.apply(Action::Rate(Rating::Good));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        let report = render_report(&app);
        assert!(report.contains("# Quiz Session Report"));
        assert!(report.contains("Source:** `embedded-cards`"));
        assert!(report.contains("Duration:** 02:05"));
        assert!(report.contains("Score:** 1/2 (50.0%)"));
        assert!(report.contains("| Again | couldn't recall | 1 | 50.0% |"));
        assert!(report.contains("| Good | recalled correctly | 1 | 50.0% |"));
        assert!(report.contains("What is PID windup?"));
        assert!(report.contains("[Again]"));
        assert!(report.contains("Bookmarked Cards"));
        assert!(report.contains("What is ownership?"));
        assert!(report.contains("Accuracy by Source"));
        assert!(report.contains("`embedded-questions`"));
    }

    #[test]
    fn pair_report_contains_team_scores_and_winner() {
        let mut app = QuizApp::with_mode(cards(), StudyMode::Pair);
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Easy));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        let report = render_report(&app);
        assert!(report.contains("Mode:** Pair Study"));
        assert!(report.contains("| Team A | 1 | 1 | 100.0% |"));
        assert!(report.contains("| Team B | 0 | 1 | 0.0% |"));
        assert!(report.contains("Result:** Team A"));
    }

    #[test]
    fn exam_report_lists_bookmarks_and_no_score() {
        let mut app = QuizApp::new(cards(), true);
        app.apply(Action::ToggleBookmark);
        app.apply(Action::Reveal);
        app.apply(Action::Next);
        let report = render_report(&app);
        assert!(report.contains("Mode:** Exam"));
        assert!(report.contains("no self-grading"));
        assert!(report.contains("Bookmarked Cards"));
        assert!(report.contains("What is ownership?"));
        assert!(!report.contains("Self-Assessment Breakdown"));
    }
}
