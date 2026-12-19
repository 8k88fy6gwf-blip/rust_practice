//! Ratatui renderer for the quiz TUI. Kept widget-only so it can be tested with
//! `TestBackend` and reused by `main.rs`.

use crate::app::{Phase, QuizApp};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, BorderType, Clear, Gauge, Paragraph, Wrap};
use ratatui::Frame;

const ACCENT: Color = Color::Cyan;
const GOOD: Color = Color::Green;
const WARN: Color = Color::Yellow;
const MUTED: Color = Color::DarkGray;
const QUESTION_COLOR: Color = Color::LightCyan;
const ANSWER_COLOR: Color = Color::LightGreen;

fn bordered(title: &str, color: Color) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
}

/// Draw the complete app screen into `frame`.
pub fn draw(frame: &mut Frame, app: &QuizApp) {
    let area = frame.area();
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(6),
        Constraint::Length(3),
    ])
    .split(area);
    let header_area = rows[0];
    let progress_area = rows[1];
    let body_area = rows[2];
    let footer_area = rows[3];

    draw_header(frame, header_area, app);
    draw_progress(frame, progress_area, app);
    draw_body(frame, body_area, app);
    draw_footer(frame, footer_area, app);

    if app.help_visible() {
        draw_help_overlay(frame, area);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &QuizApp) {
    let source = app
        .current()
        .map(|c| c.source.as_str())
        .unwrap_or("session");
    let mode_span = if app.is_exam() {
        Span::styled(
            " EXAM ",
            Style::default()
                .fg(Color::Black)
                .bg(WARN)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " QUIZ ",
            Style::default()
                .fg(Color::Black)
                .bg(GOOD)
                .add_modifier(Modifier::BOLD),
        )
    };
    let score_text = if app.is_exam() {
        format!("Reviewed {}/{}", app.completed_count(), app.cards().len())
    } else if app.score().total == 0 {
        format!("Score — / {} cards", app.cards().len())
    } else {
        format!(
            "Score {:.1}% ({}/{})",
            app.score().percent(),
            app.score().correct,
            app.score().total
        )
    };
    let line = Line::from(vec![
        Span::styled(
            "Source: ",
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
        ),
        Span::styled(source, Style::default().fg(ACCENT)),
        Span::raw("   "),
        mode_span,
        Span::raw("   "),
        Span::styled(score_text, Style::default().fg(Color::White)),
    ]);
    let paragraph =
        Paragraph::new(line).block(bordered("Rust Practice · Quiz & Flashcard Trainer", ACCENT));
    frame.render_widget(paragraph, area);
}

fn draw_progress(frame: &mut Frame, area: Rect, app: &QuizApp) {
    let ratio = app.progress_ratio().clamp(0.0, 1.0);
    let label = if app.phase() == Phase::Summary {
        format!("Complete — {} card(s)", app.cards().len())
    } else if app.is_exam() {
        format!(
            "Card {}/{} · press Enter to reveal, Enter again for next",
            app.index() + 1,
            app.cards().len()
        )
    } else {
        format!(
            "Card {}/{} · answered {}",
            app.index() + 1,
            app.cards().len(),
            app.score().total
        )
    };
    let gauge = Gauge::default()
        .block(bordered("Progress", ACCENT))
        .gauge_style(Style::default().fg(ACCENT).bg(Color::DarkGray))
        .ratio(ratio)
        .label(Span::styled(label, Style::default().fg(Color::White)));
    frame.render_widget(gauge, area);
}

fn draw_body(frame: &mut Frame, area: Rect, app: &QuizApp) {
    if app.phase() == Phase::Summary {
        draw_summary(frame, area, app);
        return;
    }
    let Some(card) = app.current() else {
        return;
    };
    let (title, color) = match app.phase() {
        Phase::Question => ("Question", ACCENT),
        Phase::Revealed => ("Answer", GOOD),
        Phase::Summary => unreachable!(),
    };
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            "Q  ",
            Style::default().fg(WARN).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            card.front.clone(),
            Style::default()
                .fg(QUESTION_COLOR)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    if app.phase() == Phase::Question {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Think through your answer first, then reveal to self-check.",
            Style::default().fg(MUTED).add_modifier(Modifier::ITALIC),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                " [Enter] ",
                Style::default()
                    .fg(Color::Black)
                    .bg(ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" Reveal answer", Style::default().fg(Color::White)),
        ]));
    } else {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "A",
            Style::default().fg(GOOD).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        for part in card.back.split('\n') {
            lines.push(Line::from(Span::styled(
                part.to_string(),
                Style::default().fg(ANSWER_COLOR),
            )));
        }
        lines.push(Line::from(""));
        if app.is_exam() {
            lines.push(Line::from(vec![
                Span::styled(
                    " [Enter] ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" Next card", Style::default().fg(Color::White)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(
                    " [y] ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(GOOD)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" I got it right    ", Style::default().fg(Color::White)),
                Span::styled(
                    " [n] ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Red)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" I missed it", Style::default().fg(Color::White)),
            ]));
        }
    }
    let paragraph = Paragraph::new(Text::from(lines))
        .block(bordered(title, color))
        .wrap(Wrap { trim: false })
        .scroll((app.scroll(), 0));
    frame.render_widget(paragraph, area);
}

fn draw_summary(frame: &mut Frame, area: Rect, app: &QuizApp) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::styled(
        "Session Complete",
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    if app.is_exam() {
        lines.push(Line::from(format!(
            "Reviewed {} card(s) in exam mode.",
            app.cards().len()
        )));
    } else {
        let pct = app.score().percent();
        let color = if pct >= 80.0 {
            GOOD
        } else if pct >= 50.0 {
            WARN
        } else {
            Color::Red
        };
        lines.push(Line::from(vec![
            Span::styled("Score: ", Style::default().fg(MUTED)),
            Span::styled(
                format!("{:.1}%", pct),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("   ({} / {})", app.score().correct, app.score().total),
                Style::default().fg(Color::White),
            ),
        ]));
        lines.push(Line::from(""));
        if app.score().missed.is_empty() {
            lines.push(Line::from(Span::styled(
                "Perfect run — no missed cards!",
                Style::default().fg(GOOD).add_modifier(Modifier::BOLD),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                format!("Review next ({}):", app.score().missed.len()),
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            )));
            for (i, miss) in app.score().missed.iter().enumerate() {
                lines.push(Line::from(vec![
                    Span::styled(format!("{}. ", i + 1), Style::default().fg(MUTED)),
                    Span::styled(miss.clone(), Style::default().fg(Color::White)),
                ]));
            }
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(
            " [r] ",
            Style::default()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Run again    ", Style::default().fg(Color::White)),
        Span::styled(
            " [Enter] ",
            Style::default()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Quit", Style::default().fg(Color::White)),
    ]));
    let paragraph = Paragraph::new(Text::from(lines))
        .block(bordered("Summary", GOOD))
        .wrap(Wrap { trim: false })
        .scroll((app.scroll(), 0));
    frame.render_widget(paragraph, area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &QuizApp) {
    let hints: Vec<(&str, &str)> = if app.help_visible() {
        vec![("Esc/Enter", "close help"), ("q", "quit")]
    } else {
        match app.phase() {
            Phase::Question => vec![
                ("Enter", "reveal"),
                ("↑/↓", "scroll"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Revealed if app.is_exam() => vec![
                ("Enter", "next"),
                ("↑/↓", "scroll"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Revealed => vec![
                ("y", "correct"),
                ("n", "missed"),
                ("↑/↓", "scroll"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Summary => vec![("r", "restart"), ("↑/↓", "scroll"), ("Enter/q", "quit")],
        }
    };
    let mut spans: Vec<Span> = Vec::new();
    for (key, desc) in hints {
        spans.push(Span::styled(
            format!(" [{key}] "),
            Style::default()
                .fg(Color::Black)
                .bg(WARN)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!("{desc}  "),
            Style::default().fg(Color::White),
        ));
    }
    let paragraph = Paragraph::new(Line::from(spans)).block(bordered("Keys", MUTED));
    frame.render_widget(paragraph, area);
}

fn draw_help_overlay(frame: &mut Frame, area: Rect) {
    let popup = centered_rect(60, 70, area);
    frame.render_widget(Clear, popup);
    let lines = vec![
        Line::from(Span::styled(
            "Keyboard Shortcuts",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("  Enter / Space   Reveal answer · next card (exam)"),
        Line::from("  y / 1           Mark current card correct (quiz)"),
        Line::from("  n / 0           Mark current card missed (quiz)"),
        Line::from("  ↑ / k, ↓ / j    Scroll content by one line"),
        Line::from("  PgUp / PgDn     Scroll by eight lines"),
        Line::from("  ?               Toggle this help"),
        Line::from("  Esc             Close help · quit session"),
        Line::from("  r               Restart session (summary screen)"),
        Line::from("  q               Quit (score summary on exit in quiz)"),
        Line::from(""),
        Line::from(Span::styled(
            "Press Esc/Enter/? to close.",
            Style::default().fg(MUTED).add_modifier(Modifier::ITALIC),
        )),
    ];
    let paragraph = Paragraph::new(Text::from(lines))
        .block(bordered("Help", WARN))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, popup);
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let w = (area.width.saturating_mul(percent_x) / 100)
        .max(24)
        .min(area.width);
    let h = (area.height.saturating_mul(percent_y) / 100)
        .max(8)
        .min(area.height);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect::new(x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Action;
    use crate::Card;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn sample_app(exam: bool) -> QuizApp {
        let cards = vec![
            Card {
                front: "What is ownership?".into(),
                back: "Each value has exactly one owner.".into(),
                source: "questions".into(),
            },
            Card {
                front: "What is a PID windup?".into(),
                back: "Integral accumulation during actuator saturation.".into(),
                source: "embedded-questions".into(),
            },
        ];
        QuizApp::new(cards, exam)
    }

    fn render_text(app: &QuizApp, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn question_screen_renders_header_progress_question_and_keys() {
        let app = sample_app(false);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("Rust Practice"), "missing title: {text}");
        assert!(text.contains("QUIZ"), "missing mode");
        assert!(text.contains("What is ownership?"), "missing question");
        assert!(!text.contains("Each value has exactly one owner."));
        assert!(text.contains("Reveal answer"));
        assert!(text.contains("Progress"));
        assert!(text.contains("[Enter]"));
    }

    #[test]
    fn revealed_quiz_shows_answer_and_grade_keys() {
        let mut app = sample_app(false);
        app.apply(Action::Reveal);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("Each value has exactly one owner."));
        assert!(text.contains("I got it right"));
        assert!(text.contains("I missed it"));
        assert!(text.contains("Answer"));
    }

    #[test]
    fn exam_mode_footer_and_revealed_next() {
        let mut app = sample_app(true);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("EXAM"));
        assert!(text.contains("Next") || text.contains("next"));
        app.apply(Action::Reveal);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("Each value has exactly one owner."));
        assert!(text.contains("Next card"));
    }

    #[test]
    fn summary_screen_shows_score_and_missed_cards() {
        let mut app = sample_app(false);
        app.apply(Action::Reveal);
        app.apply(Action::Correct);
        app.apply(Action::Reveal);
        app.apply(Action::Wrong);
        assert_eq!(app.phase(), Phase::Summary);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("Session Complete"));
        assert!(text.contains("50.0%"));
        assert!(text.contains("What is a PID windup?"));
        assert!(text.contains("Run again"));
    }

    #[test]
    fn help_overlay_renders_shortcuts() {
        let mut app = sample_app(false);
        app.apply(Action::ToggleHelp);
        let text = render_text(&app, 100, 30);
        assert!(text.contains("Keyboard Shortcuts"));
        assert!(text.contains("Reveal answer"));
        assert!(text.contains("close help"));
    }

    #[test]
    fn tiny_terminal_does_not_panic() {
        let app = sample_app(false);
        let _ = render_text(&app, 20, 8);
        let mut app = sample_app(true);
        app.apply(Action::Reveal);
        let _ = render_text(&app, 30, 10);
        app.apply(Action::ToggleHelp);
        let _ = render_text(&app, 24, 8);
    }
}
