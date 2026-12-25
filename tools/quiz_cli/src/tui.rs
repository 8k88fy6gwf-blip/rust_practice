//! Ratatui renderer for the study workspace.
//!
//! Design goals (see `DESIGN.md`): typographic hierarchy with fewer boxes, one
//! focused workspace pane, borderless sidebar sections with rules, semantic
//! theme tokens with capability tiers (`Theme`), glyph+color redundancy, rating
//! cards, dashboard stat cards, scrim help modal, and disciplined overflow.

use crate::app::{Phase, QuizApp, Rating, StudyMode};
use crate::articles::{self, ARTICLE_CATEGORIES};
use crate::catalogue::{self, TIER_ORDER};
use crate::markdown;
use crate::references;
use crate::theme::Theme;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    Wrap,
};
use ratatui::Frame;

type Row = Line<'static>;

// ---------------------------------------------------------------------------
// Public rendering entry points
// ---------------------------------------------------------------------------

/// Render with the default TrueColor theme (used by tests; production passes a
/// resolved theme from CLI/env capability detection).
pub fn draw(frame: &mut Frame, app: &QuizApp) {
    draw_with_theme(frame, app, &Theme::true_color());
}

/// Render the complete study workspace with the given semantic theme.
pub fn draw_with_theme(frame: &mut Frame, app: &QuizApp, theme: &Theme) {
    let area = frame.area();
    if area.width < 44 || area.height < 10 {
        draw_tiny(frame, area, app, theme);
        return;
    }
    let wide = area.width >= 96 && area.height >= 20;
    if wide {
        let cols = Layout::horizontal([
            Constraint::Length(30),
            Constraint::Length(1),
            Constraint::Min(48),
        ])
        .split(area);
        draw_sidebar(frame, cols[0], app, theme);
        let divider = Block::new()
            .borders(Borders::RIGHT)
            .border_style(theme.fg(theme.border));
        frame.render_widget(divider, cols[1]);
        draw_main(frame, cols[2], app, theme, true);
    } else {
        draw_main(frame, area, app, theme, false);
    }
    if app.projects_open() {
        draw_projects(frame, area, app, theme);
    } else if app.primers_open() {
        draw_primers(frame, area, app, theme);
    } else if app.references_open() {
        draw_references(frame, area, app, theme);
    }
    if app.help_visible() {
        draw_help_overlay(frame, area, theme);
    }
}

// ---------------------------------------------------------------------------
// Small style/text helpers
// ---------------------------------------------------------------------------

fn tone_rating(theme: &Theme, rating: Rating) -> Color {
    match rating {
        Rating::Again => theme.danger,
        Rating::Hard => theme.warning,
        Rating::Good => theme.success,
        Rating::Easy => theme.brand,
    }
}

fn tone_mode(theme: &Theme, mode: StudyMode) -> Color {
    match mode {
        StudyMode::Solo => theme.success,
        StudyMode::Exam => theme.warning,
        StudyMode::Pair => theme.team_b,
    }
}

fn tone_team(theme: &Theme, team: usize) -> Color {
    if team == 0 {
        theme.team_a
    } else {
        theme.team_b
    }
}

fn team_name(team: usize) -> &'static str {
    if team == 0 {
        "Team A"
    } else {
        "Team B"
    }
}

fn badge(theme: &Theme, text: &str, tone: Color) -> Span<'static> {
    Span::styled(format!(" {text} "), theme.badge_style(tone))
}

fn key_chip(theme: &Theme, key: &str) -> Span<'static> {
    Span::styled(format!(" {key} "), theme.key_style())
}

fn muted(theme: &Theme, text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), theme.muted_style())
}

fn strong(theme: &Theme, text: impl Into<String>, tone: Color) -> Span<'static> {
    Span::styled(text.into(), theme.bold(tone))
}

fn fit(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= width {
        return text.to_string();
    }
    if width == 1 {
        return "…".to_string();
    }
    let mut out: String = chars.into_iter().take(width - 1).collect();
    out.push('…');
    out
}

fn rule_line(theme: &Theme, width: usize) -> Row {
    Row::from(Span::styled(
        "─".repeat(width.max(1)),
        theme.fg(theme.border),
    ))
}

fn section_rule(theme: &Theme, title: &str, width: usize) -> Row {
    let title = title.to_uppercase();
    let used = title.chars().count() + 1;
    let dash = width.saturating_sub(used);
    Row::from(vec![
        Span::styled(title, theme.bold(theme.muted)),
        Span::raw(" "),
        Span::styled("─".repeat(dash), theme.fg(theme.border)),
    ])
}

fn progress_bar(theme: &Theme, ratio: f64, width: usize) -> Vec<Span<'static>> {
    let w = width.max(1);
    let filled = ((ratio.clamp(0.0, 1.0) * w as f64).round() as usize).min(w);
    vec![
        Span::styled("█".repeat(filled), theme.bold(theme.accent)),
        Span::styled("░".repeat(w - filled), theme.fg(theme.border)),
    ]
}

fn progress_dots(theme: &Theme, app: &QuizApp) -> Row {
    if app.cards().is_empty() || app.cards().len() > 12 {
        return Row::from("");
    }
    let mut spans: Vec<Span> = Vec::new();
    for i in 0..app.cards().len() {
        let (glyph, style) = if app.phase() == Phase::Summary || i < app.index() {
            match app.ratings().get(i).and_then(|r| *r) {
                Some(r) if r.is_correct() => ("✓", theme.bold(tone_rating(theme, r))),
                Some(Rating::Again) => ("✗", theme.bold(tone_rating(theme, Rating::Again))),
                Some(r) => ("◆", theme.bold(tone_rating(theme, r))),
                None => ("●", theme.fg(theme.muted)),
            }
        } else if i == app.index() && app.phase() != Phase::Summary {
            ("◉", theme.bold(theme.accent))
        } else {
            ("○", theme.fg(theme.border))
        };
        spans.push(Span::styled(glyph, style));
        if i + 1 < app.cards().len() {
            spans.push(Span::raw(" "));
        }
    }
    Row::from(spans)
}

fn study_tip(app: &QuizApp) -> &'static str {
    match app.phase() {
        Phase::Question => {
            if app.is_pair() {
                "Discuss with your team, agree on an answer, then reveal together."
            } else {
                "Answer aloud in your own words before revealing — retrieval beats rereading."
            }
        }
        Phase::Revealed => {
            if app.is_exam() {
                "Read the full answer; switch to Quiz or Pair Study to test yourself."
            } else {
                "Explain why it works, then grade honestly: Again/Hard enter the review queue."
            }
        }
        Phase::Summary => {
            "Drill missed/bookmarked cards with r while fresh, then export and share the report."
        }
    }
}

// ---------------------------------------------------------------------------
// Tiny fallback
// ---------------------------------------------------------------------------

fn draw_tiny(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    if app.help_visible() {
        let paragraph = Paragraph::new(
            "Help: Enter reveal · 1-4 grade · b bookmark · l Library · r review · a restart · e export · ? help · q quit",
        )
        .style(theme.primary())
        .wrap(Wrap { trim: false });
        frame.render_widget(paragraph, area);
        return;
    }
    if app.projects_open() {
        let p = app.projects_selected_entry();
        let body = match p {
            Some(proj) => format!(
                "Projects ({}) — [{}] {}\nEsc/p back · ←/→ tier · ↑/↓ select",
                app.projects_visible().len(),
                proj.code,
                proj.title
            ),
            None => "Projects Catalogue — none matching".to_string(),
        };
        frame.render_widget(
            Paragraph::new(body)
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    if app.primers_open() {
        let a = app.primers_selected_entry();
        let body = match a {
            Some(art) => format!(
                "Primers ({}) — {}\nEsc/d back · ←/→ category · ↑/↓ select",
                app.primers_visible().len(),
                art.title
            ),
            None => "Primers Library — none matching".to_string(),
        };
        frame.render_widget(
            Paragraph::new(body)
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    if app.references_open() {
        let cats = references::categories();
        let cat = cats.get(app.references_category().min(cats.len().saturating_sub(1)));
        let body = match cat {
            Some(c) => format!(
                "Rust References ({}/{}) — {}\n{} references\nEsc/l back · ←/→ category · ↑/↓ scroll",
                app.references_category() + 1,
                cats.len(),
                c.title,
                c.entries.len()
            ),
            None => "Rust References — none loaded".to_string(),
        };
        frame.render_widget(
            Paragraph::new(body)
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    let mut text = format!(
        "{} · {} · Card {}/{}",
        app.mode().label(),
        app.source_label(),
        if app.cards().is_empty() {
            0
        } else {
            app.index() + 1
        },
        app.cards().len()
    );
    match app.phase() {
        Phase::Question => {
            if let Some(c) = app.current() {
                text.push_str(&format!("\nQ: {}", c.front));
            }
        }
        Phase::Revealed => {
            if let Some(c) = app.current() {
                text.push_str(&format!("\nQ: {}\nA: {}", c.front, c.back));
            }
        }
        Phase::Summary => {
            text.push_str(&format!(
                "\nScore {:.0}% ({}/{})",
                app.score().percent(),
                app.score().correct,
                app.score().total
            ));
        }
    }
    let paragraph = Paragraph::new(text)
        .style(theme.primary())
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

// ---------------------------------------------------------------------------
// Main column: app bar + focused workspace + footer
// ---------------------------------------------------------------------------

fn draw_main(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme, wide: bool) {
    let (header_h, footer_h, middle_h) = if wide {
        (2u16, 3u16, area.height.saturating_sub(5))
    } else if area.height >= 17 {
        (3u16, 3u16, area.height.saturating_sub(6))
    } else {
        (2u16, 2u16, area.height.saturating_sub(4))
    };
    let rows = Layout::vertical([
        Constraint::Length(header_h),
        Constraint::Min(2.min(middle_h.max(1))),
        Constraint::Length(footer_h),
    ])
    .split(area);
    draw_appbar(frame, rows[0], app, theme, wide, !wide && header_h >= 3);
    draw_body(frame, rows[1], app, theme);
    draw_footer(frame, rows[2], app, theme, footer_h >= 3);
}

fn draw_appbar(
    frame: &mut Frame,
    area: Rect,
    app: &QuizApp,
    theme: &Theme,
    wide: bool,
    compact_progress: bool,
) {
    let mode_tone = tone_mode(theme, app.mode());
    let phase_tone = match app.phase() {
        Phase::Question => theme.brand,
        Phase::Revealed => theme.success,
        Phase::Summary => theme.success,
    };
    let phase_label = match app.phase() {
        Phase::Question => "QUESTION",
        Phase::Revealed => "ANSWER",
        Phase::Summary => "SUMMARY",
    };
    let card_pos = if app.cards().is_empty() {
        "Card 0/0".to_string()
    } else {
        format!("Card {}/{}", app.index() + 1, app.cards().len())
    };
    let right_text = if app.phase() == Phase::Summary {
        format!("Complete · {} cards", app.cards().len())
    } else {
        card_pos.clone()
    };

    // Compute the badge budget so the brand/source/badges never clip.
    let mode_label = app.mode().label().to_uppercase();
    let team_badge = if app.is_pair() && app.phase() != Phase::Summary {
        Some(format!("▶ {}", app.active_team_name()))
    } else {
        None
    };
    let bookmarked = app.phase() != Phase::Summary && app.is_bookmarked(app.index());
    let badges_w = mode_label.chars().count()
        + 2
        + 1
        + phase_label.chars().count()
        + 2
        + team_badge.as_ref().map_or(0, |t| t.chars().count() + 3)
        + if bookmarked { 2 } else { 0 };

    let use_right = area.width >= 78;
    let right_w = if use_right {
        right_text.chars().count() as u16 + 1
    } else {
        0
    };
    let budget = area.width.saturating_sub(right_w) as usize;
    let full_brand = "◆ Rust Practice";
    let brand = if budget >= full_brand.chars().count() + badges_w + 12 {
        full_brand
    } else {
        "◆"
    };
    let sep = "  ›  ";
    let fixed_no_source = brand.chars().count() + badges_w;
    let max_source = budget.saturating_sub(fixed_no_source + sep.chars().count());
    let source_str = app.source_label();
    let include_source = max_source >= 3 && !source_str.is_empty();
    let source_fit = if include_source {
        fit(source_str, max_source.min(if wide { 24 } else { 18 }))
    } else {
        String::new()
    };

    let mut spans: Vec<Span> = Vec::new();
    spans.push(Span::styled(brand.to_string(), theme.bold(theme.brand)));
    if include_source {
        spans.push(Span::styled(sep.to_string(), theme.fg(theme.border)));
        spans.push(Span::styled(source_fit, theme.bold(theme.accent)));
    }
    spans.push(Span::raw("  "));
    spans.push(badge(theme, &mode_label, mode_tone));
    spans.push(Span::raw(" "));
    spans.push(badge(theme, phase_label, phase_tone));
    if let Some(team) = team_badge {
        spans.push(Span::raw(" "));
        spans.push(badge(theme, &team, tone_team(theme, app.active_team())));
    }
    if bookmarked {
        spans.push(Span::raw(" "));
        spans.push(Span::styled("★", theme.bold(theme.bookmark)));
    }
    if !use_right && !compact_progress {
        let suffix = format!("  ·  {card_pos}");
        if spans
            .iter()
            .map(|s| s.content.chars().count())
            .sum::<usize>()
            + suffix.chars().count()
            <= budget
        {
            spans.push(Span::styled(suffix, theme.muted_style()));
        }
    }

    let content_area = Rect::new(area.x, area.y, area.width, 1);
    if use_right {
        let split = Layout::horizontal([Constraint::Min(20), Constraint::Length(right_w)])
            .split(content_area);
        frame.render_widget(
            Paragraph::new(Row::from(spans)).style(theme.primary()),
            split[0],
        );
        frame.render_widget(
            Paragraph::new(Row::from(Span::styled(right_text, theme.bold(theme.text))))
                .alignment(Alignment::Right),
            split[1],
        );
    } else {
        frame.render_widget(
            Paragraph::new(Row::from(spans)).style(theme.primary()),
            content_area,
        );
    }

    if area.height >= 3 {
        // Compact progress line: bar + position + score/turn.
        let ratio = app.position_ratio().clamp(0.0, 1.0);
        let bar_w = (area.width as usize / 4).clamp(8, 24);
        let mut row = vec![muted(theme, "Progress ")];
        row.extend(progress_bar(theme, ratio, bar_w));
        row.push(Span::raw("  "));
        row.push(strong(theme, card_pos, theme.text));
        row.push(Span::styled(" · ", theme.fg(theme.border)));
        row.push(strong(
            theme,
            format!("{:.0}%", ratio * 100.0),
            theme.accent,
        ));
        if !app.is_exam() {
            row.push(Span::styled(" · ", theme.fg(theme.border)));
            row.push(muted(theme, format!("streak {}", app.streak())));
        }
        if app.is_pair() && app.phase() != Phase::Summary {
            row.push(Span::styled(" · ", theme.fg(theme.border)));
            row.push(Span::styled(
                format!("{}'s turn", app.active_team_name()),
                theme.active_style(tone_team(theme, app.active_team())),
            ));
        }
        frame.render_widget(
            Paragraph::new(Row::from(row)).style(theme.primary()),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
        frame.render_widget(
            Paragraph::new(rule_line(theme, area.width as usize)),
            Rect::new(area.x, area.y + 2, area.width, 1),
        );
    } else {
        frame.render_widget(
            Paragraph::new(rule_line(theme, area.width as usize)),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme, show_info: bool) {
    frame.render_widget(
        Paragraph::new(rule_line(theme, area.width as usize)),
        Rect::new(area.x, area.y, area.width, 1),
    );

    let hints: Vec<(&str, &str)> = if app.help_visible() {
        vec![("Esc/Enter", "close help"), ("q", "quit")]
    } else {
        match app.phase() {
            Phase::Question => vec![
                ("Enter", "reveal"),
                ("p", "Projects"),
                ("d", "Primers"),
                ("l", "Refs"),
                ("T", "theme"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Revealed if app.is_exam() => vec![
                ("Enter", "next"),
                ("p", "Projects"),
                ("d", "Primers"),
                ("l", "Refs"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Revealed => vec![
                ("1-4", "grade"),
                ("p", "Projects"),
                ("d", "Primers"),
                ("l", "Refs"),
                ("?", "help"),
                ("q", "quit"),
            ],
            Phase::Summary => vec![
                ("r", "review"),
                ("a", "restart"),
                ("e", "export"),
                ("p", "Projects"),
                ("d", "Primers"),
                ("q", "quit"),
            ],
        }
    };
    let mut spans: Vec<Span> = Vec::new();
    for (idx, (key, desc)) in hints.iter().enumerate() {
        if idx > 0 {
            spans.push(Span::styled("  ·  ", theme.fg(theme.border)));
        }
        spans.push(key_chip(theme, key));
        spans.push(Span::raw(" "));
        spans.push(muted(theme, *desc));
    }
    frame.render_widget(
        Paragraph::new(Row::from(spans))
            .style(theme.primary())
            .wrap(Wrap { trim: true }),
        Rect::new(area.x, area.y + 1, area.width, 1),
    );

    if show_info && area.height >= 3 {
        let w = area.width as usize;
        let info: Row = if !app.status().is_empty() {
            Row::from(vec![
                Span::styled("● ", theme.bold(theme.warning)),
                Span::styled(
                    fit(app.status(), w.saturating_sub(2)),
                    theme.bold(theme.warning),
                ),
            ])
        } else if app.is_pair() && app.phase() != Phase::Summary {
            Row::from(Span::styled(
                fit(
                    &format!(
                        "{}'s turn — discuss aloud, then pass the keyboard to {}.",
                        app.active_team_name(),
                        team_name(1 - app.active_team())
                    ),
                    w,
                ),
                theme.dim_style(),
            ))
        } else {
            Row::from(Span::styled(
                fit(&format!("Tip: {}", study_tip(app)), w),
                theme.dim_style(),
            ))
        };
        frame.render_widget(
            Paragraph::new(info).style(theme.primary()),
            Rect::new(area.x, area.y + 2, area.width, 1),
        );
    }
}

// ---------------------------------------------------------------------------
// Sidebar (wide layout): typographic sections with rules, no boxes
// ---------------------------------------------------------------------------

fn draw_sidebar(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    if area.width < 24 || area.height < 12 {
        return;
    }
    let inner = Rect::new(area.x + 1, area.y, area.width - 2, area.height);
    let width = inner.width as usize;
    let rows = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(4),
        Constraint::Length(4),
        Constraint::Length(5),
        Constraint::Min(3),
    ])
    .split(inner);

    // --- DECK ---
    let deck_lines = vec![
        section_rule(theme, "Deck", width),
        Row::from(Span::styled(
            fit(app.source_label(), width),
            theme.bold(theme.accent),
        )),
        Row::from({
            let mut spans = vec![badge(
                theme,
                app.mode().label(),
                tone_mode(theme, app.mode()),
            )];
            if app.is_review_session() {
                spans.push(Span::raw(" "));
                spans.push(badge(theme, "REVIEW", theme.warning));
            }
            spans
        }),
        Row::from(""),
    ];
    frame.render_widget(
        Paragraph::new(Text::from(deck_lines)).style(theme.primary()),
        rows[0],
    );

    // --- PROGRESS ---
    let ratio = app.position_ratio().clamp(0.0, 1.0);
    let bar_w = width.min(24);
    let mut card_spans = vec![muted(theme, "Card ")];
    if app.cards().is_empty() {
        card_spans.push(strong(theme, "0/0", theme.text));
    } else {
        card_spans.push(strong(
            theme,
            format!("{}/{}", app.index() + 1, app.cards().len()),
            theme.text,
        ));
    }
    card_spans.push(Span::styled("  ·  ", theme.fg(theme.border)));
    card_spans.push(strong(
        theme,
        format!("{:.0}%", ratio * 100.0),
        theme.accent,
    ));
    let bar_spans = progress_bar(theme, ratio, bar_w);
    let progress_lines = vec![
        section_rule(theme, "Progress", width),
        Row::from(card_spans),
        Row::from(bar_spans),
        progress_dots(theme, app),
    ];
    frame.render_widget(
        Paragraph::new(Text::from(progress_lines)).style(theme.primary()),
        rows[1],
    );

    // --- SCORE / TEAMS ---
    let mut score_lines = vec![section_rule(
        theme,
        if app.is_pair() { "Teams" } else { "Score" },
        width,
    )];
    if app.is_pair() {
        for team in 0..2 {
            let active = app.phase() != Phase::Summary && app.active_team() == team;
            let marker = if active { "▶ " } else { "  " };
            let s = &app.team_scores()[team];
            let value = if s.total == 0 {
                "—".to_string()
            } else {
                format!("{}/{} · {:.0}%", s.correct, s.total, s.percent())
            };
            let style = if active {
                theme.active_style(tone_team(theme, team))
            } else {
                theme.bold(tone_team(theme, team))
            };
            score_lines.push(Row::from(vec![
                Span::styled(marker, style),
                Span::styled(format!("{:<7}", team_name(team)), style),
                Span::styled(value, style),
            ]));
        }
        score_lines.push(Row::from({
            let mut spans = Vec::new();
            if app.phase() == Phase::Summary {
                let winner = match app.pair_winner() {
                    Some(0) => "★ Team A wins!".to_string(),
                    Some(1) => "★ Team B wins!".to_string(),
                    _ => "★ Tie!".to_string(),
                };
                spans.push(Span::styled(winner, theme.bold(theme.warning)));
            } else if !app.is_exam() {
                spans.push(muted(
                    theme,
                    format!("Streak {} · best {}", app.streak(), app.best_streak()),
                ));
            }
            spans
        }));
    } else {
        let score = app.score();
        let pct = score.percent();
        let score_line = if app.is_exam() {
            Row::from(vec![
                muted(theme, "Reviewed "),
                strong(
                    theme,
                    format!("{}/{}", app.completed_count(), app.cards().len()),
                    theme.text,
                ),
            ])
        } else if score.total == 0 {
            Row::from(vec![
                muted(theme, "Score "),
                strong(theme, "—", theme.muted),
                muted(theme, format!(" / {} cards", app.cards().len())),
            ])
        } else {
            Row::from(vec![
                muted(theme, "Score "),
                Span::styled(
                    format!("{pct:.0}%"),
                    Style::default()
                        .fg(theme.score_tone(pct))
                        .add_modifier(Modifier::BOLD),
                ),
                muted(theme, format!("  ({}/{})", score.correct, score.total)),
            ])
        };
        score_lines.push(score_line);
        let detail_line = if app.is_exam() {
            Row::from(muted(theme, format!("Bookmarks {}", app.bookmark_count())))
        } else {
            Row::from(vec![
                muted(theme, "Streak "),
                strong(theme, format!("{}", app.streak()), theme.warning),
                muted(theme, format!("  best {}", app.best_streak())),
            ])
        };
        score_lines.push(detail_line);
        score_lines.push(Row::from(""));
    }
    frame.render_widget(
        Paragraph::new(Text::from(score_lines)).style(theme.primary()),
        rows[2],
    );

    // --- SESSION & WORKSPACES ---
    let session_lines = vec![
        section_rule(theme, "Workspace", width),
        Row::from(vec![
            muted(theme, "Time "),
            strong(theme, app.elapsed_formatted(), theme.text),
            Span::styled("  ·  ", theme.fg(theme.border)),
            muted(theme, "★ "),
            Span::styled(
                format!("{}", app.bookmark_count()),
                theme.bold(theme.bookmark),
            ),
            Span::styled("  ! ", theme.fg(theme.warning)),
            Span::styled(format!("{}", app.review_count()), theme.bold(theme.warning)),
        ]),
        Row::from(vec![
            key_chip(theme, "p"),
            Span::raw(" "),
            Span::styled("Projects", theme.primary()),
            muted(theme, format!("  {}/200", app.submitted_projects_count())),
        ]),
        Row::from(vec![
            key_chip(theme, "d"),
            Span::raw(" "),
            Span::styled("Primers", theme.primary()),
            muted(
                theme,
                format!(
                    "   {}/{}",
                    app.read_article_count(),
                    articles::articles().len()
                ),
            ),
        ]),
        Row::from(vec![
            key_chip(theme, "l"),
            Span::raw(" "),
            Span::styled("Refs", theme.primary()),
            Span::styled(" · ", theme.fg(theme.border)),
            key_chip(theme, "T"),
            Span::raw(" "),
            Span::styled(theme.name, theme.muted_style()),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(Text::from(session_lines)).style(theme.primary()),
        rows[3],
    );

    // --- STATUS / STUDY TIP ---
    let mut tip_lines: Vec<Row> = Vec::new();
    if !app.status().is_empty() {
        tip_lines.push(Row::from(vec![
            Span::styled("● ", theme.bold(theme.warning)),
            Span::styled(app.status().to_string(), theme.bold(theme.warning)),
        ]));
    }
    tip_lines.push(section_rule(theme, "Study Tip", width));
    tip_lines.push(Row::from(vec![
        Span::styled("▌ ", theme.bold(theme.accent)),
        Span::styled(study_tip(app), theme.dim_style()),
    ]));
    frame.render_widget(
        Paragraph::new(Text::from(tip_lines))
            .style(theme.primary())
            .wrap(Wrap { trim: false }),
        rows[4],
    );
}

// ---------------------------------------------------------------------------
// Focused body workspace
// ---------------------------------------------------------------------------

fn draw_body(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    // Single focus ring for the whole app.
    let focus = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.fg(theme.border_focus));
    frame.render_widget(&focus, area);
    let inner = focus.inner(area);
    if inner.width < 6 || inner.height < 2 {
        return;
    }
    // Horizontal padding of 2 cells; leaves room for a scrollbar in the right padding.
    let content = Rect::new(
        inner.x + 2,
        inner.y,
        inner.width.saturating_sub(4),
        inner.height,
    );
    if content.width == 0 {
        return;
    }
    let scrollbar_area = Rect::new(
        area.x + area.width.saturating_sub(2),
        inner.y,
        1,
        inner.height,
    );

    match app.phase() {
        Phase::Summary => draw_summary(frame, content, scrollbar_area, app, theme),
        Phase::Question | Phase::Revealed => {
            draw_card(frame, content, scrollbar_area, app, theme);
        }
    }
}

fn render_scrollbar(
    frame: &mut Frame,
    area: Rect,
    viewport_height: u16,
    app: &QuizApp,
    theme: &Theme,
) {
    let max_scroll = app.max_scroll() as usize;
    let viewport = viewport_height as usize;
    if max_scroll == 0 || viewport == 0 || area.width == 0 || area.height == 0 {
        return;
    }
    let mut state = ScrollbarState::new(max_scroll + viewport)
        .viewport_content_length(viewport)
        .position((app.scroll() as usize).min(max_scroll));
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("█")
        .track_symbol(Some("│"))
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_style(theme.bold(theme.accent))
        .track_style(theme.fg(theme.border));
    frame.render_stateful_widget(scrollbar, area, &mut state);
}

fn draw_card(frame: &mut Frame, content: Rect, scrollbar_area: Rect, app: &QuizApp, theme: &Theme) {
    let Some(card) = app.current() else {
        return;
    };
    let show_strip = app.phase() == Phase::Revealed
        && !app.is_exam()
        && content.width >= 58
        && content.height >= 13;
    let (content_area, strip_area) = if show_strip {
        let rows = Layout::vertical([Constraint::Min(5), Constraint::Length(6)]).split(content);
        (rows[0], Some(rows[1]))
    } else {
        (content, None)
    };

    let mut lines: Vec<Row> = Vec::new();
    // Meta row
    lines.push(Row::from(vec![
        badge(theme, &fit(&card.source, 20), theme.info),
        muted(
            theme,
            format!("  Card {} of {}", app.index() + 1, app.cards().len()),
        ),
        Span::styled("  ·  ", theme.fg(theme.border)),
        muted(theme, app.current_due_label()),
        if app.is_bookmarked(app.index()) {
            Span::styled("   ★ bookmarked", theme.bold(theme.bookmark))
        } else {
            Span::raw("")
        },
    ]));
    lines.push(Row::from(""));

    if app.phase() == Phase::Question {
        lines.push(Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled("QUESTION", theme.bold(theme.accent)),
            muted(theme, "   retrieval check"),
        ]));
        lines.push(Row::from(""));
        lines.push(markdown::render_inline_line(
            &card.front,
            theme,
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        ));
        lines.push(Row::from(""));
        let prompt = if app.is_pair() {
            format!(
                "{}: discuss and agree on an answer aloud, then reveal to compare and grade.",
                app.active_team_name()
            )
        } else {
            "Answer aloud in your own words, then reveal to compare.".to_string()
        };
        lines.push(Row::from(vec![
            Span::styled("▸ ", theme.bold(theme.accent)),
            Span::styled(prompt, theme.dim_style()),
        ]));
        lines.push(Row::from(""));
        let mut hints = vec![
            key_chip(theme, "Enter"),
            Span::raw(" "),
            Span::styled("Reveal answer", theme.primary()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "b"),
            Span::raw(" "),
            Span::styled("Bookmark", theme.primary()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "?"),
            Span::raw(" "),
            Span::styled("Help", theme.primary()),
        ];
        if app.is_pair() {
            hints.splice(
                0..0,
                vec![
                    Span::styled(
                        format!("{}  ", app.active_team_name()),
                        theme.active_style(tone_team(theme, app.active_team())),
                    ),
                    Span::styled("·  ", theme.fg(theme.border)),
                ],
            );
        }
        lines.push(Row::from(hints));
    } else {
        // Revealed
        lines.push(Row::from(vec![
            Span::styled("▸ ", theme.fg(theme.muted)),
            Span::styled("QUESTION  ", theme.bold(theme.muted)),
            Span::styled(card.front.clone(), theme.muted_style()),
        ]));
        lines.push(Row::from(""));
        lines.push(Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.success)),
            Span::styled("ANSWER", theme.bold(theme.success)),
        ]));
        lines.push(Row::from(""));
        for part in card.back.split('\n') {
            lines.push(markdown::render_inline_line(
                part,
                theme,
                Style::default().fg(theme.answer),
            ));
        }
        lines.push(Row::from(""));
        if app.is_exam() {
            lines.push(Row::from(vec![
                Span::styled("▸ ", theme.bold(theme.accent)),
                Span::styled(
                    "Read through the answer, then advance to the next card.",
                    theme.dim_style(),
                ),
            ]));
            lines.push(Row::from(""));
            lines.push(Row::from(vec![
                key_chip(theme, "Enter"),
                Span::raw(" "),
                Span::styled("Next card", theme.primary()),
                Span::styled("  ·  ", theme.fg(theme.border)),
                key_chip(theme, "b"),
                Span::raw(" "),
                Span::styled("Bookmark", theme.primary()),
            ]));
        } else {
            let who = if app.is_pair() {
                format!("{} — ", app.active_team_name())
            } else {
                String::new()
            };
            lines.push(Row::from(vec![
                Span::styled("▌ ", theme.bold(theme.accent)),
                Span::styled("RECALL CHECK", theme.bold(theme.accent)),
                if app.is_pair() {
                    Span::raw("  ")
                } else {
                    Span::raw("")
                },
                if app.is_pair() {
                    Span::styled(
                        app.active_team_name().to_string(),
                        theme.active_style(tone_team(theme, app.active_team())),
                    )
                } else {
                    Span::raw("")
                },
            ]));
            lines.push(Row::from(Span::styled(
                format!(
                    "{who}Explain the answer in your own words, then grade your recall honestly."
                ),
                theme.dim_style(),
            )));
            lines.push(Row::from(Span::styled(
                format!("Review history: {}", app.current_progress_summary()),
                theme.dim_style(),
            )));
            lines.push(Row::from(""));
            if strip_area.is_none() {
                // Narrow fallback: inline 4-level grading guide.
                lines.push(Row::from(vec![
                    key_chip(theme, "1"),
                    Span::raw(" "),
                    Span::styled("Again", theme.bold(theme.danger)),
                    Span::styled(" couldn't recall   ·   ", theme.muted_style()),
                    key_chip(theme, "2"),
                    Span::raw(" "),
                    Span::styled("Hard", theme.bold(theme.warning)),
                    Span::styled(" recalled with effort", theme.muted_style()),
                ]));
                lines.push(Row::from(vec![
                    key_chip(theme, "3"),
                    Span::raw(" "),
                    Span::styled("Good", theme.bold(theme.success)),
                    Span::styled(" recalled correctly   ·   ", theme.muted_style()),
                    key_chip(theme, "4"),
                    Span::raw(" "),
                    Span::styled("Easy", theme.bold(theme.brand)),
                    Span::styled(" instant recall", theme.muted_style()),
                ]));
            }
            lines.push(Row::from(Span::styled(
                "Again/Hard join the review queue; Good/Easy count as successful recall. Bookmark anything for later.",
                theme.dim_style(),
            )));
        }
    }

    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .style(theme.primary())
            .wrap(Wrap { trim: false })
            .scroll((app.scroll(), 0)),
        content_area,
    );
    render_scrollbar(frame, scrollbar_area, content_area.height, app, theme);

    if let Some(strip) = strip_area {
        draw_rating_strip(frame, strip, app, theme);
    }
}

fn draw_rating_strip(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    if area.width < 48 || area.height < 4 {
        return;
    }
    let gap = 1u16;
    let card_w = (area.width.saturating_sub(gap * 3)) / 4;
    if card_w < 10 {
        return;
    }
    let total_w = card_w * 4 + gap * 3;
    let start_x = area.x + area.width.saturating_sub(total_w) / 2;
    let team_prefix = if app.is_pair() {
        format!("{} grades: ", app.active_team_name())
    } else {
        String::new()
    };
    for (idx, rating) in Rating::ALL.iter().enumerate() {
        let x = start_x + idx as u16 * (card_w + gap);
        let rect = Rect::new(x, area.y, card_w, area.height.min(6));
        let tone = tone_rating(theme, *rating);
        let next_days = app.preview_next_days(*rating);
        let hint = format!(
            "{} · +{next_days}d",
            if rating.needs_review() {
                "review queue"
            } else {
                "counts as recall"
            }
        );
        let title = Row::from(vec![
            key_chip(theme, &rating.key().to_string()),
            Span::raw(" "),
            Span::styled(format!("{} ", rating.label()), theme.bold(tone)),
        ]);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.fg(tone))
            .title_top(title);
        let inner = block.inner(rect);
        frame.render_widget(block.style(theme.overlay_style()), rect);
        let lines = vec![
            Row::from(Span::styled(
                format!("{team_prefix}{}", rating.description()),
                theme.muted_style(),
            )),
            Row::from(Span::styled(hint, theme.dim_style())),
        ];
        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            inner,
        );
    }
}

// ---------------------------------------------------------------------------
// Summary dashboard
// ---------------------------------------------------------------------------

fn draw_summary(
    frame: &mut Frame,
    content: Rect,
    scrollbar_area: Rect,
    app: &QuizApp,
    theme: &Theme,
) {
    let use_cards = content.width >= 62 && content.height >= 12;
    let (cards_area, body_area) = if use_cards {
        let rows = Layout::vertical([Constraint::Length(4), Constraint::Min(4)]).split(content);
        (Some(rows[0]), rows[1])
    } else {
        (None, content)
    };
    if let Some(area) = cards_area {
        draw_stat_cards(frame, area, app, theme);
    }

    let mut lines: Vec<Row> = Vec::new();
    lines.push(Row::from(vec![
        Span::styled("▌ ", theme.bold(theme.success)),
        Span::styled("Session Complete", theme.bold(theme.success)),
        Span::raw("  "),
        badge(theme, app.mode().label(), tone_mode(theme, app.mode())),
        if app.is_review_session() {
            Span::raw(" ")
        } else {
            Span::raw("")
        },
        if app.is_review_session() {
            badge(theme, "REVIEW", theme.warning)
        } else {
            Span::raw("")
        },
        muted(theme, format!("  ·  {}", app.elapsed_formatted())),
    ]));
    lines.push(Row::from(""));

    if app.is_exam() {
        lines.push(Row::from(Span::styled(
            format!(
                "Reviewed {} card(s) in exam mode (no self-grading).",
                app.completed_count()
            ),
            theme.primary(),
        )));
    } else if !use_cards {
        let pct = app.score().percent();
        lines.push(Row::from(vec![
            muted(theme, "Score "),
            Span::styled(format!("{pct:.1}%"), theme.bold(theme.score_tone(pct))),
            muted(
                theme,
                format!(
                    " ({}/{}) · best streak {} · bookmarks {} · review {}",
                    app.score().correct,
                    app.score().total,
                    app.best_streak(),
                    app.bookmark_count(),
                    app.review_count()
                ),
            ),
        ]));
        lines.push(Row::from(""));
    }

    if app.is_pair() {
        lines.push(Row::from(Span::styled(
            "Team Results",
            theme.bold(theme.team_b),
        )));
        for team in 0..2 {
            let s = &app.team_scores()[team];
            lines.push(Row::from(vec![
                Span::styled("  ", theme.primary()),
                Span::styled(
                    format!("{:<7}", team_name(team)),
                    theme.bold(tone_team(theme, team)),
                ),
                strong(
                    theme,
                    format!(" {} / {} correct ({:.1}%)", s.correct, s.total, s.percent()),
                    theme.text,
                ),
            ]));
        }
        let result = match app.pair_winner() {
            Some(0) => "★ Team A wins!",
            Some(1) => "★ Team B wins!",
            _ => "★ It's a tie!",
        };
        lines.push(Row::from(Span::styled(
            format!("  {result}"),
            theme.bold(theme.warning),
        )));
        lines.push(Row::from(""));
    }

    let counts = app.rating_counts();
    let rated: u32 = counts.iter().sum();
    if rated > 0 {
        lines.push(Row::from(Span::styled(
            "Self-assessment breakdown",
            theme.bold(theme.accent),
        )));
        let bar_w = 16usize;
        for rating in Rating::ALL {
            let c = counts[rating.index()];
            let share = if rated > 0 {
                the_f64_share(c, rated)
            } else {
                0.0
            };
            let filled = ((share * bar_w as f64).round() as usize).min(bar_w);
            let tone = tone_rating(theme, rating);
            lines.push(Row::from(vec![
                Span::styled(format!("  {:<5} ", rating.label()), theme.bold(tone)),
                strong(theme, format!("{c:>3}  "), theme.text),
                Span::styled("█".repeat(filled), theme.fg(tone)),
                Span::styled("░".repeat(bar_w - filled), theme.fg(theme.border)),
                Span::styled(format!("  {}", rating.description()), theme.dim_style()),
            ]));
        }
        lines.push(Row::from(""));
    }

    let per_source = app.per_source_stats();
    if !per_source.is_empty() {
        lines.push(Row::from(Span::styled(
            "Accuracy by source",
            theme.bold(theme.accent),
        )));
        for (source, correct, total) in per_source {
            let pct = if total > 0 {
                100.0 * f64::from(correct) / f64::from(total)
            } else {
                0.0
            };
            lines.push(Row::from(vec![
                Span::styled(format!("  {:<22} ", fit(&source, 22)), theme.primary()),
                Span::styled(
                    format!("{correct}/{total} ({pct:.0}%)"),
                    theme.bold(theme.score_tone(pct)),
                ),
            ]));
        }
        lines.push(Row::from(""));
    }

    let missed = app.missed_indices();
    lines.push(Row::from(Span::styled(
        format!("Missed / needs review ({})", missed.len()),
        theme.bold(theme.danger),
    )));
    if missed.is_empty() {
        lines.push(Row::from(Span::styled(
            "  ✓ None — all clear!",
            theme.bold(theme.success),
        )));
    } else {
        for &i in &missed {
            if let Some(card) = app.cards().get(i) {
                let rating = app.ratings().get(i).and_then(|r| *r);
                let label = rating.map(Rating::label).unwrap_or("—");
                let tone = rating.map(|r| tone_rating(theme, r)).unwrap_or(theme.muted);
                let glyph = match rating {
                    Some(Rating::Again) => "✗",
                    Some(Rating::Hard) => "◆",
                    _ => "•",
                };
                lines.push(Row::from(vec![
                    Span::styled(format!("  {glyph} "), theme.fg(tone)),
                    Span::styled(format!("[{label}] "), theme.bold(tone)),
                    Span::styled(card.front.clone(), theme.primary()),
                    Span::styled(format!("  ({})", card.source), theme.dim_style()),
                ]));
            }
        }
    }
    lines.push(Row::from(""));

    let bookmarked = app.bookmarked_indices();
    lines.push(Row::from(Span::styled(
        format!("Bookmarked ({})", bookmarked.len()),
        theme.bold(theme.bookmark),
    )));
    if bookmarked.is_empty() {
        lines.push(Row::from(Span::styled("  None.", theme.dim_style())));
    } else {
        for i in bookmarked {
            if let Some(card) = app.cards().get(i) {
                lines.push(Row::from(vec![
                    Span::styled("  ★ ", theme.bold(theme.bookmark)),
                    Span::styled(card.front.clone(), theme.primary()),
                    Span::styled(format!("  ({})", card.source), theme.dim_style()),
                ]));
            }
        }
    }
    lines.push(Row::from(""));
    lines.push(Row::from(vec![
        key_chip(theme, "r"),
        Span::raw(" "),
        Span::styled("Review missed", theme.primary()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "a"),
        Span::raw(" "),
        Span::styled("Restart all", theme.primary()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "e"),
        Span::raw(" "),
        Span::styled("Export report", theme.primary()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "Enter/q"),
        Span::raw(" "),
        Span::styled("Quit", theme.primary()),
    ]));

    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .style(theme.primary())
            .wrap(Wrap { trim: false })
            .scroll((app.scroll(), 0)),
        body_area,
    );
    render_scrollbar(frame, scrollbar_area, body_area.height, app, theme);
}

fn the_f64_share(part: u32, total: u32) -> f64 {
    if total == 0 {
        0.0
    } else {
        f64::from(part) / f64::from(total)
    }
}

fn draw_stat_cards(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    let cards: Vec<(&str, String, String, Color)> = if app.is_exam() {
        vec![
            (
                "Reviewed",
                format!("{}", app.completed_count()),
                format!("of {} cards", app.cards().len()),
                theme.brand,
            ),
            (
                "Bookmarks",
                format!("{}", app.bookmark_count()),
                "saved for later".to_string(),
                theme.bookmark,
            ),
            (
                "Review queue",
                format!("{}", app.review_count()),
                "flagged cards".to_string(),
                theme.warning,
            ),
            (
                "Time",
                app.elapsed_formatted(),
                app.source_label().to_string(),
                theme.accent,
            ),
        ]
    } else {
        let pct = app.score().percent();
        vec![
            (
                "Score",
                format!("{pct:.1}%"),
                format!("{}/{} correct", app.score().correct, app.score().total),
                theme.score_tone(pct),
            ),
            (
                "Best streak",
                format!("{}", app.best_streak()),
                format!("current {}", app.streak()),
                theme.warning,
            ),
            (
                "Review queue",
                format!("{}", app.review_count()),
                "r to drill".to_string(),
                theme.danger,
            ),
            (
                "Bookmarks",
                format!("{}", app.bookmark_count()),
                format!("time {}", app.elapsed_formatted()),
                theme.bookmark,
            ),
        ]
    };
    let gap = 1u16;
    let n = cards.len() as u16;
    let card_w = (area.width.saturating_sub(gap * (n - 1))) / n;
    if card_w < 8 {
        return;
    }
    for (i, (label, value, detail, tone)) in cards.into_iter().enumerate() {
        let x = area.x + i as u16 * (card_w + gap);
        let rect = Rect::new(x, area.y, card_w, area.height.min(4));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.fg(theme.border))
            .title_top(Row::from(Span::styled(
                format!(" {label} "),
                theme.muted_style(),
            )));
        let inner = block.inner(rect);
        frame.render_widget(block, rect);
        let line = Row::from(vec![
            strong(theme, value, tone),
            Span::raw("  "),
            Span::styled(
                fit(&detail, inner.width.saturating_sub(6) as usize),
                theme.dim_style(),
            ),
        ]);
        frame.render_widget(Paragraph::new(line).style(theme.primary()), inner);
    }
}

// ---------------------------------------------------------------------------
// 200-Project Master Catalogue browser & detail screen
// ---------------------------------------------------------------------------

fn render_generic_scrollbar(
    frame: &mut Frame,
    area: Rect,
    position: usize,
    total_lines: usize,
    viewport: usize,
    theme: &Theme,
) {
    if total_lines <= viewport || viewport == 0 || area.width == 0 || area.height == 0 {
        return;
    }
    let mut state = ScrollbarState::new(total_lines)
        .viewport_content_length(viewport)
        .position(position.min(total_lines.saturating_sub(viewport)));
    let sb = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("█")
        .track_symbol(Some("│"))
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_style(theme.bold(theme.accent))
        .track_style(theme.fg(theme.border));
    frame.render_stateful_widget(sb, area, &mut state);
}

fn draw_projects(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    apply_scrim(frame, area);
    if area.width < 40 || area.height < 10 {
        return;
    }
    let popup = Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    );
    frame.render_widget(Clear, popup);
    let title = Row::from(vec![
        Span::styled(" 200-Project Master Catalogue ", theme.bold(theme.brand)),
        Span::styled(
            format!(" · {}/200 submitted ", app.submitted_projects_count()),
            theme.muted_style(),
        ),
    ]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.fg(theme.border_focus))
        .title_top(title)
        .style(theme.overlay_style());
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    if inner.width < 24 || inner.height < 4 {
        return;
    }
    let rows = Layout::vertical([Constraint::Min(2), Constraint::Length(1)]).split(inner);
    if app.projects_detail_open() {
        draw_project_detail(frame, rows[0], rows[1], app, theme);
        return;
    }

    let left_w = (rows[0].width / 4).clamp(17, 22);
    let cols = Layout::horizontal([
        Constraint::Length(left_w),
        Constraint::Length(1),
        Constraint::Min(18),
    ])
    .split(rows[0]);

    let mut tier_lines = Vec::new();
    for (i, key) in TIER_ORDER.iter().enumerate() {
        let active = i == app.projects_tier();
        let marker = if active { "▶ " } else { "  " };
        let style = if active {
            theme.active_style(theme.accent)
        } else {
            theme.muted_style()
        };
        let label = format!(
            "{} ({})",
            catalogue::tier_label(key),
            catalogue::tier_count(key)
        );
        tier_lines.push(Row::from(vec![
            Span::styled(marker, theme.bold(theme.accent)),
            Span::styled(fit(&label, left_w.saturating_sub(2) as usize), style),
        ]));
    }
    frame.render_widget(
        Paragraph::new(Text::from(tier_lines)).style(theme.primary()),
        cols[0],
    );
    frame.render_widget(
        Block::new()
            .borders(Borders::RIGHT)
            .border_style(theme.fg(theme.border)),
        cols[1],
    );

    let visible = app.projects_visible();
    let right_rows = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(cols[2]);
    let header_line = if app.projects_search_active() {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled("Search: ", theme.bold(theme.accent)),
            Span::styled(format!("{}█", app.projects_query()), theme.bold(theme.text)),
            muted(
                theme,
                format!("   {} matches · Enter apply · Esc clear", visible.len()),
            ),
        ])
    } else if !app.projects_query().trim().is_empty() {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(
                format!("Filter: \"{}\"", app.projects_query().trim()),
                theme.bold(theme.accent),
            ),
            muted(
                theme,
                format!("   {} matches · / edit · Esc clear", visible.len()),
            ),
        ])
    } else {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(
                catalogue::tier_full_name(app.projects_tier_key()),
                theme.bold(theme.accent),
            ),
            muted(theme, format!("   {} projects", visible.len())),
        ])
    };
    frame.render_widget(
        Paragraph::new(Text::from(vec![
            header_line,
            rule_line(theme, cols[2].width as usize),
        ]))
        .style(theme.primary()),
        right_rows[0],
    );

    let list_area = right_rows[1];
    if visible.is_empty() {
        frame.render_widget(
            Paragraph::new("No projects match this search. Press Esc to clear.")
                .style(theme.muted_style()),
            list_area,
        );
    } else {
        let selected = app.projects_selected().min(visible.len() - 1);
        let lines_per = 2usize;
        let vis_count = (list_area.height as usize / lines_per).max(1);
        let mut start = selected.saturating_sub(vis_count / 2);
        let max_start = visible.len().saturating_sub(vis_count);
        start = start.min(max_start);
        let content_w = list_area.width.saturating_sub(2) as usize;

        let mut lines = Vec::new();
        for (idx, p) in visible.iter().enumerate().skip(start).take(vis_count) {
            let is_sel = idx == selected;
            let submitted = app.is_project_submitted(&p.id);
            let sub_mark = if submitted { "[x]" } else { "[ ]" };
            let sub_style = if submitted {
                theme.bold(theme.success)
            } else {
                theme.muted_style()
            };
            let title_style = if is_sel {
                theme.active_style(theme.brand)
            } else {
                theme.bold(theme.text)
            };
            let marker = if is_sel { "▸ " } else { "  " };
            let prefix = format!(" {sub_mark} {:<6} ", p.code);
            let title_max = content_w.saturating_sub(prefix.len() + 2);
            lines.push(Row::from(vec![
                Span::styled(marker, theme.bold(theme.accent)),
                Span::styled(format!("{sub_mark} "), sub_style),
                Span::styled(format!("{:<6} ", p.code), theme.bold(theme.info)),
                Span::styled(fit(&p.title, title_max.max(6)), title_style),
            ]));
            let meta = format!("        {} · {}", p.concepts, p.stack);
            lines.push(Row::from(Span::styled(
                fit(&meta, content_w),
                theme.dim_style(),
            )));
        }
        frame.render_widget(
            Paragraph::new(Text::from(lines)).style(theme.primary()),
            list_area,
        );
        render_generic_scrollbar(frame, list_area, start, visible.len(), vis_count, theme);
    }

    let footer_line = Row::from(vec![
        key_chip(theme, "←/→"),
        Span::raw(" "),
        muted(theme, "tier"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "↑/↓"),
        Span::raw(" "),
        muted(theme, "select"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Enter"),
        Span::raw(" "),
        muted(theme, "spec & hints"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "/"),
        Span::raw(" "),
        muted(theme, "search"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "d"),
        Span::raw(" "),
        muted(theme, "Primers"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Esc"),
        Span::raw(" "),
        muted(theme, "back"),
    ]);
    frame.render_widget(Paragraph::new(footer_line).style(theme.primary()), rows[1]);
}

fn draw_project_detail(frame: &mut Frame, body: Rect, footer: Rect, app: &QuizApp, theme: &Theme) {
    let Some(p) = app.projects_selected_entry() else {
        return;
    };
    let w = body.width.saturating_sub(3) as usize;
    let mut md = format!(
        "# [{}] {}\n\n{}\n\n\
        ## Core Specs\n\n\
        - **Tier:** {}\n\
        - **Concepts:** {}\n\
        - **Primary Stack:** `{}`\n\
        - **{}:** {}\n\
        - **Time Budget:** `{} ms` | **ID:** `{}`\n\n\
        ## Architecture Blueprint\n\n{}\n\n\
        ## Exercises\n\n",
        p.code,
        p.title,
        p.summary,
        catalogue::tier_full_name(&p.tier),
        p.concepts,
        p.stack,
        p.stretch_label,
        p.stretch,
        p.time_limit_ms,
        p.id,
        p.architecture
    );
    for (i, ex) in p.exercises.iter().enumerate() {
        md.push_str(&format!("{}. {}\n", i + 1, ex));
    }
    md.push_str("\n## Progressive Hints (press `h` to reveal)\n\n");
    let revealed = app.projects_hint_level();
    if revealed == 0 {
        md.push_str(
            "> Hints are hidden to protect your retrieval practice. Press `h` to reveal Hint 1.\n",
        );
    } else {
        for (i, h) in p.hints.iter().take(revealed).enumerate() {
            md.push_str(&format!("- **Hint {}:** {}\n", i + 1, h));
        }
        if revealed < p.hints.len() {
            md.push_str(&format!(
                "\n> Press `h` again to reveal Hint {}/{}.\n",
                revealed + 1,
                p.hints.len()
            ));
        }
    }
    md.push_str(&format!(
        "\n## Grader & Files\n\n```bash\n{}\n{}\n```\n\n\
        - **Template:** `catalogue/{}`\n\
        - **Hidden tests:** `catalogue/{}`\n\
        - **Reference solution:** `catalogue/{}`\n\n\
        ## References\n\n",
        p.grader_init_cmd(),
        p.grader_grade_cmd(),
        p.template,
        p.tests,
        p.solution
    ));
    for r in &p.references {
        md.push_str(&format!("- {r}\n"));
    }

    let lines = markdown::render_markdown(&md, w, theme);
    let total = lines.len();
    let max_scroll = total.saturating_sub(body.height as usize);
    let scroll = (app.projects_scroll() as usize).min(max_scroll);
    let content_area = Rect::new(body.x, body.y, body.width.saturating_sub(2), body.height);
    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .style(theme.primary())
            .wrap(Wrap { trim: false })
            .scroll((scroll as u16, 0)),
        content_area,
    );
    render_generic_scrollbar(frame, body, scroll, total, body.height as usize, theme);

    let sub_badge = if app.is_project_submitted(&p.id) {
        badge(theme, "SUBMITTED", theme.success)
    } else {
        badge(theme, "NOT STARTED", theme.muted)
    };
    let mut f_spans = vec![
        sub_badge,
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "h"),
        Span::raw(" "),
        muted(theme, format!("hints ({revealed}/3)")),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "y"),
        Span::raw(" "),
        muted(theme, "copy init cmd"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "j/k"),
        Span::raw(" "),
        muted(theme, "scroll"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Esc"),
        Span::raw(" "),
        muted(theme, "back"),
    ];
    if !app.status().is_empty() {
        f_spans.push(Span::styled(" · ", theme.fg(theme.border)));
        f_spans.push(Span::styled(
            fit(app.status(), 30),
            theme.bold(theme.warning),
        ));
    }
    frame.render_widget(
        Paragraph::new(Row::from(f_spans)).style(theme.primary()),
        footer,
    );
}

// ---------------------------------------------------------------------------
// Articles & Primers Markdown Reader
// ---------------------------------------------------------------------------

fn draw_primers(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    apply_scrim(frame, area);
    if area.width < 40 || area.height < 10 {
        return;
    }
    let popup = Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    );
    frame.render_widget(Clear, popup);
    let total_articles = articles::articles().len();
    let title = Row::from(vec![
        Span::styled(" Articles & Primers Reader ", theme.bold(theme.brand)),
        Span::styled(
            format!(" · {}/{total_articles} read ", app.read_article_count()),
            theme.muted_style(),
        ),
    ]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.fg(theme.border_focus))
        .title_top(title)
        .style(theme.overlay_style());
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    if inner.width < 24 || inner.height < 4 {
        return;
    }
    let rows = Layout::vertical([Constraint::Min(2), Constraint::Length(1)]).split(inner);
    if app.primers_reader_open() {
        draw_primer_reader(frame, rows[0], rows[1], app, theme);
        return;
    }

    let left_w = (rows[0].width / 4).clamp(18, 24);
    let cols = Layout::horizontal([
        Constraint::Length(left_w),
        Constraint::Length(1),
        Constraint::Min(18),
    ])
    .split(rows[0]);

    let mut cat_lines = Vec::new();
    for (i, cat) in ARTICLE_CATEGORIES.iter().enumerate() {
        let active = i == app.primers_category();
        let marker = if active { "▶ " } else { "  " };
        let style = if active {
            theme.active_style(theme.accent)
        } else {
            theme.muted_style()
        };
        let cat_items = articles::filter_articles(cat, "");
        let read_n = cat_items
            .iter()
            .filter(|a| app.is_article_read(a.id))
            .count();
        let label = format!(
            "{} ({read_n}/{})",
            articles::category_label(cat),
            cat_items.len()
        );
        cat_lines.push(Row::from(vec![
            Span::styled(marker, theme.bold(theme.accent)),
            Span::styled(fit(&label, left_w.saturating_sub(2) as usize), style),
        ]));
    }
    frame.render_widget(
        Paragraph::new(Text::from(cat_lines)).style(theme.primary()),
        cols[0],
    );
    frame.render_widget(
        Block::new()
            .borders(Borders::RIGHT)
            .border_style(theme.fg(theme.border)),
        cols[1],
    );

    let visible = app.primers_visible();
    let q = app.primers_query().trim().to_ascii_lowercase();
    let right_rows = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(cols[2]);
    let header_line = if app.primers_search_active() {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled("Search: ", theme.bold(theme.accent)),
            Span::styled(format!("{}█", app.primers_query()), theme.bold(theme.text)),
            muted(
                theme,
                format!("   {} articles · Enter apply · Esc clear", visible.len()),
            ),
        ])
    } else if !q.is_empty() {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(
                format!("Full-text search: \"{}\"", app.primers_query().trim()),
                theme.bold(theme.accent),
            ),
            muted(
                theme,
                format!("   {} articles · / edit · Esc clear", visible.len()),
            ),
        ])
    } else {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(
                articles::category_label(app.primers_category_key()),
                theme.bold(theme.accent),
            ),
            muted(
                theme,
                format!(
                    "   {} in-depth articles (LeetCode · Puzzles · DS · CS Theory · Systems · Crypto)",
                    visible.len()
                ),
            ),
        ])
    };
    frame.render_widget(
        Paragraph::new(Text::from(vec![
            header_line,
            rule_line(theme, cols[2].width as usize),
        ]))
        .style(theme.primary()),
        right_rows[0],
    );

    let list_area = right_rows[1];
    if visible.is_empty() {
        frame.render_widget(
            Paragraph::new("No articles match this search. Press Esc to clear.")
                .style(theme.muted_style()),
            list_area,
        );
    } else {
        let selected = app.primers_selected().min(visible.len() - 1);
        let lines_per = 3usize;
        let vis_count = (list_area.height as usize / lines_per).max(1);
        let mut start = selected.saturating_sub(vis_count / 2);
        let max_start = visible.len().saturating_sub(vis_count);
        start = start.min(max_start);
        let content_w = list_area.width.saturating_sub(2) as usize;

        let mut lines = Vec::new();
        for (idx, a) in visible.iter().enumerate().skip(start).take(vis_count) {
            let is_sel = idx == selected;
            let is_read = app.is_article_read(a.id);
            let read_mark = if is_read { "✓ " } else { "○ " };
            let read_style = if is_read {
                theme.bold(theme.success)
            } else {
                theme.muted_style()
            };
            let title_style = if is_sel {
                theme.active_style(theme.brand)
            } else {
                theme.bold(theme.text)
            };
            let marker = if is_sel { "▸ " } else { "  " };
            let match_info = if q.is_empty() {
                format!("~{}m", a.est_minutes())
            } else {
                format!("~{}m · {} hits", a.est_minutes(), a.content_match_count(&q))
            };
            lines.push(Row::from(vec![
                Span::styled(marker, theme.bold(theme.accent)),
                Span::styled(read_mark, read_style),
                Span::styled(
                    fit(
                        a.title,
                        content_w.saturating_sub(match_info.len() + 6).max(10),
                    ),
                    title_style,
                ),
                Span::styled(format!("  {match_info}"), theme.muted_style()),
            ]));
            lines.push(Row::from(Span::styled(
                fit(&format!("    {}", a.subtitle), content_w),
                theme.dim_style(),
            )));
            lines.push(Row::from(Span::styled(
                fit(&format!("    tags: {}", a.tags.join(" · ")), content_w),
                theme.fg(theme.border),
            )));
        }
        frame.render_widget(
            Paragraph::new(Text::from(lines)).style(theme.primary()),
            list_area,
        );
        render_generic_scrollbar(frame, list_area, start, visible.len(), vis_count, theme);
    }

    let footer_line = Row::from(vec![
        key_chip(theme, "←/→"),
        Span::raw(" "),
        muted(theme, "category"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "↑/↓"),
        Span::raw(" "),
        muted(theme, "select"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Enter"),
        Span::raw(" "),
        muted(theme, "read"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "m"),
        Span::raw(" "),
        muted(theme, "mark read"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "/"),
        Span::raw(" "),
        muted(theme, "search text"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Esc"),
        Span::raw(" "),
        muted(theme, "back"),
    ]);
    frame.render_widget(Paragraph::new(footer_line).style(theme.primary()), rows[1]);
}

fn draw_primer_reader(frame: &mut Frame, body: Rect, footer: Rect, app: &QuizApp, theme: &Theme) {
    let Some(a) = app.primers_selected_entry() else {
        return;
    };
    let head_rows = Layout::vertical([Constraint::Length(2), Constraint::Min(2)]).split(body);
    let rendered = markdown::render_markdown(
        a.content,
        head_rows[1].width.saturating_sub(3) as usize,
        theme,
    );
    let total = rendered.len().max(1);
    let viewport = head_rows[1].height as usize;
    let max_scroll = total.saturating_sub(viewport);
    let scroll = (app.primers_scroll() as usize).min(max_scroll);
    let pct = (scroll * 100)
        .checked_div(max_scroll)
        .map_or(100, |p| p.min(100));
    let is_read = app.is_article_read(a.id);

    let mut header_spans = vec![
        if is_read {
            badge(theme, "READ ✓", theme.success)
        } else {
            badge(theme, "UNREAD", theme.info)
        },
        Span::raw(" "),
        Span::styled(
            fit(a.title, head_rows[0].width.saturating_sub(42) as usize),
            theme.bold(theme.brand),
        ),
        muted(
            theme,
            format!(
                "   ~{}m · Line {}/{total} · {pct}%",
                a.est_minutes(),
                scroll + 1
            ),
        ),
    ];
    if !app.primers_query().trim().is_empty() {
        header_spans.push(Span::styled(
            format!(" · /\"{}\"", app.primers_query().trim()),
            theme.bold(theme.warning),
        ));
    }
    frame.render_widget(
        Paragraph::new(Text::from(vec![
            Row::from(header_spans),
            rule_line(theme, head_rows[0].width as usize),
        ]))
        .style(theme.primary()),
        head_rows[0],
    );

    let content_area = Rect::new(
        head_rows[1].x,
        head_rows[1].y,
        head_rows[1].width.saturating_sub(2),
        head_rows[1].height,
    );
    frame.render_widget(
        Paragraph::new(Text::from(rendered))
            .style(theme.primary())
            .wrap(Wrap { trim: false })
            .scroll((scroll as u16, 0)),
        content_area,
    );
    render_generic_scrollbar(frame, head_rows[1], scroll, total, viewport, theme);

    let mut f_spans = vec![
        key_chip(theme, "j/k"),
        Span::raw(" "),
        muted(theme, "scroll"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "PgDn/Space"),
        Span::raw(" "),
        muted(theme, "page"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "g/G"),
        Span::raw(" "),
        muted(theme, "top/end"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "m"),
        Span::raw(" "),
        muted(theme, if is_read { "unread" } else { "mark read" }),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "n/N"),
        Span::raw(" "),
        muted(theme, "match"),
        Span::styled(" · ", theme.fg(theme.border)),
        key_chip(theme, "Esc"),
        Span::raw(" "),
        muted(theme, "back"),
    ];
    if !app.status().is_empty() {
        f_spans.push(Span::styled(" · ", theme.fg(theme.border)));
        f_spans.push(Span::styled(
            fit(app.status(), 26),
            theme.bold(theme.warning),
        ));
    }
    frame.render_widget(
        Paragraph::new(Row::from(f_spans)).style(theme.primary()),
        footer,
    );
}

// ---------------------------------------------------------------------------
// Rust References library screen
// ---------------------------------------------------------------------------

fn draw_references(frame: &mut Frame, area: Rect, app: &QuizApp, theme: &Theme) {
    apply_scrim(frame, area);
    if area.width < 40 || area.height < 10 {
        return;
    }
    let popup = Rect::new(
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        area.height.saturating_sub(2),
    );
    if popup.width < 30 || popup.height < 8 {
        return;
    }
    frame.render_widget(Clear, popup);
    let title = Row::from(vec![
        Span::styled(" Rust References ", theme.bold(theme.brand)),
        Span::styled(" · curated library ", theme.muted_style()),
    ]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.fg(theme.border_focus))
        .title_top(title)
        .style(theme.overlay_style());
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    if inner.width < 24 || inner.height < 4 {
        return;
    }
    let rows = Layout::vertical([Constraint::Min(2), Constraint::Length(1)]).split(inner);
    let body = rows[0];
    let footer = rows[1];

    if app.references_detail_open() {
        draw_reference_detail(frame, body, footer, app, theme);
        return;
    }

    let cats = references::categories();
    if cats.is_empty() {
        frame.render_widget(
            Paragraph::new("No references loaded.")
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            body,
        );
        return;
    }
    let active_idx = app.references_category().min(cats.len() - 1);
    let active = &cats[active_idx];
    let query = app.references_query().trim().to_string();
    let filtering = !query.is_empty();

    let left_w = (body.width / 3).clamp(18, 26);
    let cols = Layout::horizontal([
        Constraint::Length(left_w),
        Constraint::Length(1),
        Constraint::Min(16),
    ])
    .split(body);
    let left = cols[0];
    let divider = cols[1];
    let right = cols[2];

    // Category list (left pane)
    let mut cat_lines: Vec<Row> = Vec::new();
    for (i, cat) in cats.iter().enumerate() {
        let is_active = i == active_idx;
        let marker = if is_active { "▶ " } else { "  " };
        let style = if is_active {
            theme.active_style(theme.accent)
        } else {
            theme.muted_style()
        };
        cat_lines.push(Row::from(vec![
            Span::styled(marker, theme.bold(theme.accent)),
            Span::styled(fit(&cat.title, left_w.saturating_sub(2) as usize), style),
        ]));
    }
    frame.render_widget(
        Paragraph::new(Text::from(cat_lines)).style(theme.primary()),
        left,
    );
    frame.render_widget(
        Block::new()
            .borders(Borders::RIGHT)
            .border_style(theme.fg(theme.border)),
        divider,
    );

    let visible = app.references_visible();
    let right_rows = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(right);
    let header_line = if app.references_search_active() {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled("Search: ", theme.bold(theme.accent)),
            Span::styled(
                format!("{}█", app.references_query()),
                theme.bold(theme.text),
            ),
            Span::styled(
                format!(
                    "   {} matches · Enter apply · Esc clear · Ctrl+U clear all",
                    visible.len()
                ),
                theme.muted_style(),
            ),
        ])
    } else if filtering {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(
                format!("Search results: \"{query}\""),
                theme.bold(theme.accent),
            ),
            Span::styled(
                format!("   {} matches  ·  / edit · Esc clear", visible.len()),
                theme.muted_style(),
            ),
        ])
    } else {
        Row::from(vec![
            Span::styled("▌ ", theme.bold(theme.accent)),
            Span::styled(active.title.clone(), theme.bold(theme.accent)),
            Span::styled(
                format!(
                    "   {} references  ·  {}/{}",
                    active.entries.len(),
                    active_idx + 1,
                    cats.len()
                ),
                theme.muted_style(),
            ),
        ])
    };
    frame.render_widget(
        Paragraph::new(Text::from(vec![
            header_line,
            rule_line(theme, right.width as usize),
        ]))
        .style(theme.primary()),
        right_rows[0],
    );

    let entries_area = right_rows[1];
    if visible.is_empty() {
        let msg = vec![
            Row::from(Span::styled(
                "No references match this search.",
                theme.bold(theme.warning),
            )),
            Row::from(""),
            Row::from(Span::styled(
                "Press Esc to clear the filter, or / to edit the query.",
                theme.muted_style(),
            )),
        ];
        frame.render_widget(
            Paragraph::new(Text::from(msg))
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            entries_area,
        );
    } else {
        let selected = app.references_selected().min(visible.len() - 1);
        let lines_per_entry = 2usize;
        let visible_count = (entries_area.height as usize / lines_per_entry).max(1);
        let mut start = selected.saturating_sub(visible_count / 2);
        if selected >= start + visible_count {
            start = selected + 1 - visible_count;
        }
        let max_start = visible.len().saturating_sub(visible_count);
        start = start.min(max_start);
        let selection_visible = selected >= start && selected < start + visible_count;
        let needs_scroll = visible.len() > visible_count;
        let content_w = if needs_scroll {
            entries_area.width.saturating_sub(2) as usize
        } else {
            entries_area.width as usize
        };
        let mut entry_lines: Vec<Row> = Vec::new();
        for (idx, (_cat, entry)) in visible.iter().enumerate().skip(start).take(visible_count) {
            let is_selected = idx == selected;
            let marker = if is_selected { "▸ " } else { "• " };
            let marker_style = theme.bold(theme.accent);
            let title_budget = content_w
                .saturating_sub(2)
                .min(entry.title.chars().count().max(4));
            let title = fit(&entry.title, title_budget.max(1));
            let used_title = title.chars().count();
            let remaining = content_w.saturating_sub(2 + used_title + 3);
            let title_style = if is_selected {
                theme.active_style(theme.accent)
            } else {
                theme.bold(theme.text)
            };
            let mut line = vec![
                Span::styled(marker, marker_style),
                Span::styled(title, title_style),
            ];
            if !entry.description.is_empty() && remaining >= 6 {
                line.push(Span::styled(" — ", theme.fg(theme.border)));
                line.push(Span::styled(
                    fit(&entry.description, remaining),
                    theme.muted_style(),
                ));
            }
            entry_lines.push(Row::from(line));
            let url_text = if filtering {
                format!("{}  · {}", entry.url, _cat.title)
            } else {
                entry.url.clone()
            };
            entry_lines.push(Row::from(Span::styled(
                format!("  {}", fit(&url_text, content_w.saturating_sub(2))),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::UNDERLINED),
            )));
        }
        frame.render_widget(
            Paragraph::new(Text::from(entry_lines)).style(theme.primary()),
            entries_area,
        );
        if needs_scroll && selection_visible {
            let mut state = ScrollbarState::new(visible.len())
                .viewport_content_length(visible_count)
                .position(selected);
            let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .thumb_symbol("█")
                .track_symbol(Some("│"))
                .begin_symbol(None)
                .end_symbol(None)
                .thumb_style(theme.bold(theme.accent))
                .track_style(theme.fg(theme.border));
            let sb_area = Rect::new(
                entries_area.x + entries_area.width.saturating_sub(1),
                entries_area.y,
                1,
                entries_area.height,
            );
            frame.render_stateful_widget(scrollbar, sb_area, &mut state);
        }
    }

    let footer_line = if app.references_search_active() {
        Row::from(vec![
            key_chip(theme, "type"),
            Span::raw(" "),
            Span::styled("filter", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Enter"),
            Span::raw(" "),
            Span::styled("apply", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Esc"),
            Span::raw(" "),
            Span::styled("clear", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Ctrl+U"),
            Span::raw(" "),
            Span::styled("clear all", theme.muted_style()),
        ])
    } else if filtering {
        Row::from(vec![
            key_chip(theme, "↑/↓"),
            Span::raw(" "),
            Span::styled("select", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Enter"),
            Span::raw(" "),
            Span::styled("detail", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "/"),
            Span::raw(" "),
            Span::styled("edit search", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Esc"),
            Span::raw(" "),
            Span::styled("clear", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "l"),
            Span::raw(" "),
            Span::styled("back", theme.muted_style()),
        ])
    } else {
        Row::from(vec![
            key_chip(theme, "←/→"),
            Span::raw(" "),
            Span::styled("category", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "↑/↓"),
            Span::raw(" "),
            Span::styled("select", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Enter"),
            Span::raw(" "),
            Span::styled("detail", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "/"),
            Span::raw(" "),
            Span::styled("search", theme.muted_style()),
            Span::styled("  ·  ", theme.fg(theme.border)),
            key_chip(theme, "Esc/l"),
            Span::raw(" "),
            Span::styled("back", theme.muted_style()),
        ])
    };
    frame.render_widget(Paragraph::new(footer_line).style(theme.primary()), footer);
}

fn draw_reference_detail(
    frame: &mut Frame,
    body: Rect,
    footer: Rect,
    app: &QuizApp,
    theme: &Theme,
) {
    let Some((cat, entry)) = app.references_selected_entry() else {
        return;
    };
    let mut lines: Vec<Row> = vec![
        Row::from(vec![
            badge(theme, &fit(&cat.title, 28), theme.info),
            muted(
                theme,
                format!(
                    "  ·  {}/{}",
                    app.references_category() + 1,
                    references::categories().len()
                ),
            ),
        ]),
        Row::from(""),
        Row::from(Span::styled(entry.title.clone(), theme.bold(theme.brand))),
        Row::from(""),
    ];
    if entry.description.is_empty() {
        lines.push(Row::from(Span::styled(
            "No description provided.",
            theme.dim_style(),
        )));
    } else {
        lines.push(Row::from(Span::styled(
            entry.description.clone(),
            theme.primary(),
        )));
    }
    lines.push(Row::from(""));
    lines.push(Row::from(Span::styled("URL", theme.bold(theme.muted))));
    lines.push(Row::from(Span::styled(
        entry.url.clone(),
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::UNDERLINED),
    )));
    lines.push(Row::from(""));
    lines.push(Row::from(Span::styled(
        "Press y to copy this URL to the clipboard via OSC 52 (works over SSH).",
        theme.dim_style(),
    )));
    if !app.status().is_empty() {
        lines.push(Row::from(""));
        lines.push(Row::from(vec![
            Span::styled("● ", theme.bold(theme.warning)),
            Span::styled(app.status().to_string(), theme.bold(theme.warning)),
        ]));
    }
    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .style(theme.primary())
            .wrap(Wrap { trim: false }),
        body,
    );
    let footer_line = Row::from(vec![
        key_chip(theme, "y"),
        Span::raw(" "),
        Span::styled("copy URL", theme.muted_style()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "Esc/Enter"),
        Span::raw(" "),
        Span::styled("back", theme.muted_style()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "?"),
        Span::raw(" "),
        Span::styled("help", theme.muted_style()),
        Span::styled("  ·  ", theme.fg(theme.border)),
        key_chip(theme, "q"),
        Span::raw(" "),
        Span::styled("quit", theme.muted_style()),
    ]);
    frame.render_widget(Paragraph::new(footer_line).style(theme.primary()), footer);
}

// ---------------------------------------------------------------------------
// Scrim + help modal
// ---------------------------------------------------------------------------

fn apply_scrim(frame: &mut Frame, area: Rect) {
    let buffer = frame.buffer_mut();
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                let style = cell.style().add_modifier(Modifier::DIM);
                cell.set_style(style);
            }
        }
    }
}

fn help_key_line(theme: &Theme, keys: &[&str], desc: &str) -> Row {
    let mut spans: Vec<Span> = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" ", theme.primary()));
        }
        spans.push(key_chip(theme, key));
    }
    spans.push(Span::raw(" "));
    spans.push(Span::styled(desc.to_string(), theme.primary()));
    Row::from(spans)
}

fn help_heading(theme: &Theme, text: &str) -> Row {
    Row::from(Span::styled(text.to_string(), theme.bold(theme.accent)))
}

fn help_left_lines(theme: &Theme) -> Vec<Row> {
    let mut lines = vec![
        help_heading(theme, "Study flow"),
        help_key_line(
            theme,
            &["Enter", "Space"],
            "Reveal answer / next card (exam)",
        ),
    ];
    for rating in Rating::ALL {
        let tone = tone_rating(theme, rating);
        lines.push(Row::from(vec![
            Span::styled(format!(" {} ", rating.key()), theme.badge_style(tone)),
            Span::raw(" "),
            Span::styled(rating.label(), theme.bold(tone)),
            Span::styled(format!(" — {}", rating.description()), theme.muted_style()),
        ]));
    }
    lines.push(help_key_line(theme, &["y"], "Quick Good   "));
    lines.push(help_key_line(theme, &["n"], "Quick Again"));
    lines.push(Row::from(Span::styled(
        "Again/Hard cards automatically join the review queue; Good/Easy count as successful recall.",
        theme.dim_style(),
    )));
    lines
}

fn help_right_lines(theme: &Theme) -> Vec<Row> {
    vec![
        help_heading(theme, "Workspaces & tools"),
        help_key_line(
            theme,
            &["p"],
            "200-Project Master Catalogue (hints + grader)",
        ),
        help_key_line(theme, &["d"], "Primers & Articles Reader (CS, LC, puzzles)"),
        help_key_line(theme, &["l"], "Rust References Library (curated links)"),
        help_key_line(theme, &["s"], "Return to Study workspace"),
        help_key_line(
            theme,
            &["T"],
            "Cycle theme (TrueColor / 256 / 16 / NO_COLOR)",
        ),
        help_key_line(
            theme,
            &["↑", "k", "↓", "j"],
            "Scroll/select · g/G top/bottom",
        ),
        help_key_line(theme, &["PgUp", "PgDn"], "Scroll page · / live search"),
        help_key_line(
            theme,
            &["h", "y"],
            "Project detail: next Hint / copy pgrade cmd",
        ),
        help_key_line(
            theme,
            &["m", "n", "N"],
            "Primers: mark read / next & prev match",
        ),
        help_key_line(theme, &["b"], "Bookmark current card for review"),
        help_key_line(theme, &["?"], "Toggle this help"),
        Row::from(""),
        help_heading(theme, "Summary & collaboration"),
        help_key_line(theme, &["r"], "Review missed + bookmarked cards"),
        help_key_line(theme, &["a"], "Restart full deck"),
        help_key_line(theme, &["e"], "Export Markdown report"),
        help_key_line(theme, &["q", "Esc"], "Quit / go back / close overlay"),
    ]
}

fn draw_help_overlay(frame: &mut Frame, area: Rect, theme: &Theme) {
    apply_scrim(frame, area);
    let popup = centered_rect(78, 84, area, 86);
    frame.render_widget(Clear, popup);
    let title = Row::from(vec![
        Span::styled(" Help ", theme.bold(theme.brand)),
        Span::styled(" · keyboard reference ", theme.muted_style()),
    ]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.fg(theme.border_focus))
        .title_top(title)
        .style(theme.overlay_style());
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    if inner.width < 8 || inner.height < 3 {
        return;
    }
    let footer_space = 2u16.min(inner.height);
    let body = Rect::new(
        inner.x + 1,
        inner.y,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(footer_space),
    );
    let footer = Rect::new(
        inner.x + 1,
        inner.y + inner.height.saturating_sub(1),
        inner.width.saturating_sub(2),
        1,
    );

    if body.width >= 62 {
        let cols = Layout::horizontal([
            Constraint::Percentage(48),
            Constraint::Length(2),
            Constraint::Percentage(48),
        ])
        .split(body);
        frame.render_widget(
            Paragraph::new(Text::from(help_left_lines(theme)))
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            cols[0],
        );
        frame.render_widget(
            Paragraph::new(Text::from(help_right_lines(theme)))
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            cols[2],
        );
    } else {
        let mut lines = help_left_lines(theme);
        lines.push(Row::from(""));
        lines.extend(help_right_lines(theme));
        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .style(theme.primary())
                .wrap(Wrap { trim: false }),
            body,
        );
    }
    frame.render_widget(
        Paragraph::new(Row::from(vec![
            key_chip(theme, "Esc/Enter/?"),
            Span::raw(" "),
            Span::styled("close help", theme.muted_style()),
            Span::styled("   ·   ", theme.fg(theme.border)),
            key_chip(theme, "q"),
            Span::raw(" "),
            Span::styled("quit", theme.muted_style()),
        ]))
        .style(theme.primary()),
        footer,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect, max_width: u16) -> Rect {
    let w = (area.width.saturating_mul(percent_x) / 100)
        .max(24)
        .min(max_width)
        .min(area.width);
    let h = (area.height.saturating_mul(percent_y) / 100)
        .max(8)
        .min(area.height);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect::new(x, y, w, h)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Action;
    use crate::theme::ColorMode;
    use crate::Card;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn sample_app(mode: StudyMode) -> QuizApp {
        let cards = vec![
            Card {
                front: "What is ownership?".into(),
                back: "Each value has exactly one owner.".into(),
                source: "questions".into(),
            },
            Card {
                front: "What is PID windup?".into(),
                back: "Integral accumulation during actuator saturation.".into(),
                source: "embedded-questions".into(),
            },
        ];
        let mut app = QuizApp::with_mode(cards, mode);
        app.set_source_label("embedded-cards");
        app
    }

    fn render_text_with(app: &QuizApp, width: u16, height: u16, theme: &Theme) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw_with_theme(f, app, theme)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    fn render_text(app: &QuizApp, width: u16, height: u16) -> String {
        render_text_with(app, width, height, &Theme::true_color())
    }

    #[test]
    fn wide_question_screen_has_typographic_sidebar_and_appbar() {
        let app = sample_app(StudyMode::Solo);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Rust Practice"));
        assert!(text.contains("embedded-cards"));
        assert!(text.contains("QUESTION"));
        assert!(text.contains("What is ownership?"));
        assert!(!text.contains("Each value has exactly one owner."));
        assert!(text.contains("DECK"));
        assert!(text.contains("PROGRESS"));
        assert!(text.contains("SCORE"));
        assert!(text.contains("WORKSPACE"));
        assert!(text.contains("STUDY TIP"));
        assert!(text.contains("Card 1/2"));
        // Progress dots for short decks.
        assert!(text.contains('◉'));
        assert!(text.contains('○'));
        assert!(text.contains("Reveal answer"));
        assert!(text.contains("retrieval check"));
        assert!(text.contains("Projects"));
        assert!(text.contains("Primers"));
        assert!(text.contains("Refs"));
    }

    #[test]
    fn revealed_renders_answer_recall_check_and_rating_cards() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::Reveal);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Each value has exactly one owner."));
        assert!(text.contains("ANSWER"));
        assert!(text.contains("RECALL CHECK"));
        assert!(text.contains("Explain the answer in your own words"));
        assert!(text.contains("Again"));
        assert!(text.contains("Hard"));
        assert!(text.contains("Good"));
        assert!(text.contains("Easy"));
        assert!(text.contains("couldn't recall"));
        assert!(text.contains("review queue"));
        assert!(text.contains("counts as recall"));
        assert!(text.contains("+1d"));
        assert!(text.contains("+2d"));
        assert!(text.contains("+3d"));
        assert!(text.contains("+7d"));
        assert!(text.contains("Review history:"));
        assert!(text.contains("new card"));
    }

    #[test]
    fn pair_mode_renders_teams_turn_and_handoff() {
        let mut app = sample_app(StudyMode::Pair);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("PAIR STUDY"));
        assert!(text.contains("Team A"));
        assert!(text.contains("Team B"));
        assert!(text.contains("▶ Team A"));
        assert!(text.contains("Team A's turn"));
        assert!(text.contains("pass the keyboard"));
        app.apply(Action::Reveal);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Team A grades"));
        app.apply(Action::Rate(Rating::Good));
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Team B's turn"));
        assert!(text.contains("1/1"));
        // Active team is marked with the ▶ glyph and styling.
        assert!(text.contains("▶ Team B"));
    }

    #[test]
    fn summary_dashboard_shows_stat_cards_breakdowns_and_lists() {
        let mut app = sample_app(StudyMode::Pair);
        app.apply(Action::Reveal);
        app.apply(Action::ToggleBookmark);
        app.apply(Action::Rate(Rating::Easy));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        let text = render_text(&app, 120, 42);
        assert!(text.contains("Session Complete"));
        assert!(text.contains("50.0%"));
        assert!(text.contains("Best streak"));
        assert!(text.contains("Review queue"));
        assert!(text.contains("Bookmarks"));
        assert!(text.contains("Team Results"));
        assert!(text.contains("Team A wins!"));
        assert!(text.contains("Self-assessment breakdown"));
        assert!(text.contains("Again"));
        assert!(text.contains("Easy"));
        assert!(text.contains("Missed / needs review"));
        assert!(text.contains("What is PID windup?"));
        assert!(text.contains("Bookmarked (1)"));
        assert!(text.contains("What is ownership?"));
        assert!(text.contains("Review missed"));
        assert!(text.contains("Restart all"));
        assert!(text.contains("Export report"));
    }

    #[test]
    fn exam_mode_and_bookmark_indicator_render() {
        let mut app = sample_app(StudyMode::Exam);
        app.apply(Action::ToggleBookmark);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("EXAM"));
        assert!(text.contains('★'));
        assert!(text.contains("Reveal"));
        app.apply(Action::Reveal);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Each value has exactly one owner."));
        assert!(text.contains("Next card"));
        assert!(!text.contains("RECALL CHECK"));
    }

    #[test]
    fn help_modal_dims_background_and_renders_sections() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleHelp);
        let theme = Theme::true_color();
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw_with_theme(f, &app, &theme)).unwrap();
        let buffer = terminal.backend().buffer();
        let text: String = buffer.content().iter().map(|c| c.symbol()).collect();
        assert!(text.contains("Help"));
        assert!(text.contains("keyboard reference"));
        assert!(text.contains("Study flow"));
        assert!(text.contains("Workspaces & tools"));
        assert!(text.contains("Summary & collaboration"));
        assert!(text.contains("200-Project Master Catalogue"));
        assert!(text.contains("Primers & Articles Reader"));
        // Scrim dims cells outside the modal.
        let top_left = buffer.cell((0, 0)).unwrap();
        assert!(top_left.style().add_modifier.contains(Modifier::DIM));
        // Modal has an elevated surface background.
        let center = buffer.cell((60, 20)).unwrap();
        assert!(center.style().bg.is_some());
    }

    #[test]
    fn no_color_theme_renders_without_rgb_or_indexed_colors() {
        let mut app = sample_app(StudyMode::Pair);
        app.apply(Action::Reveal);
        let theme = Theme::no_color();
        let backend = TestBackend::new(120, 36);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw_with_theme(f, &app, &theme)).unwrap();
        let buffer = terminal.backend().buffer();
        for cell in buffer.content() {
            let style = cell.style();
            assert!(
                !matches!(style.fg, Some(Color::Rgb(..)) | Some(Color::Indexed(_))),
                "fg color leaked in no-color theme: {:?}",
                style.fg
            );
            assert!(
                !matches!(style.bg, Some(Color::Rgb(..)) | Some(Color::Indexed(_))),
                "bg color leaked in no-color theme: {:?}",
                style.bg
            );
        }
        let text: String = buffer.content().iter().map(|c| c.symbol()).collect();
        assert!(text.contains("Again"));
        assert!(text.contains("Team A"));
        // Glyph redundancy still conveys state without color.
        assert!(text.contains("▶ Team A"));
    }

    #[test]
    fn color_mode_resolution_in_tui_smoke() {
        let app = sample_app(StudyMode::Solo);
        for theme in [
            Theme::true_color(),
            Theme::ansi_256(),
            Theme::ansi_16(),
            Theme::no_color(),
        ] {
            let text = render_text_with(&app, 100, 30, &theme);
            assert!(text.contains("Rust Practice"));
        }
        let resolved = Theme::resolve(ColorMode::Never);
        assert_eq!(resolved.name, "no-color");
    }

    #[test]
    fn narrow_and_tiny_terminals_do_not_panic() {
        let mut app = sample_app(StudyMode::Solo);
        let text = render_text(&app, 70, 24);
        assert!(text.contains("Rust Practice"));
        assert!(text.contains("Progress"));
        app.apply(Action::Reveal);
        let _ = render_text(&app, 60, 16);
        app.apply(Action::Rate(Rating::Good));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        let _ = render_text(&app, 70, 24);
        let _ = render_text(&app, 20, 8);
        app.apply(Action::ToggleHelp);
        let _ = render_text(&app, 24, 8);
        let _ = render_text(&app, 44, 10);
    }

    #[test]
    fn references_library_renders_categories_entries_and_urls() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleReferences);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Rust References"));
        assert!(text.contains("curated library"));
        assert!(text.contains("This repository"));
        assert!(text.contains("ROADMAP.md"));
        assert!(text.contains("category"));
        assert!(text.contains("back"));

        app.apply(Action::NextCategory);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Official documentation & books"));
        assert!(text.contains("The Rust Programming Language"));
        assert!(text.contains("doc.rust-lang.org/book"));

        // Jump to embedded category via repeated NextCategory.
        let cats = crate::references::categories();
        let embedded_idx = cats
            .iter()
            .position(|c| c.title.contains("Embedded"))
            .unwrap();
        while app.references_category() != embedded_idx {
            app.apply(Action::NextCategory);
        }
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Embedded Rust & robotics"));
        assert!(text.contains("The Embedded Rust Book"));
        assert!(text.contains("docs.rust-embedded.org/book"));

        app.apply(Action::ToggleReferences);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("What is ownership?"));
    }

    #[test]
    fn references_library_selection_moves_and_auto_scrolls_long_categories() {
        let mut app = sample_app(StudyMode::Solo);
        let cats = crate::references::categories();
        let embedded_idx = cats
            .iter()
            .position(|c| c.title.contains("Embedded"))
            .unwrap();
        app.apply(Action::ToggleReferences);
        while app.references_category() != embedded_idx {
            app.apply(Action::NextCategory);
        }
        let len = app.references_list_len();
        assert!(len > 10);
        app.apply(Action::PageDown);
        assert_eq!(app.references_selected(), 8.min(len - 1));
        for _ in 0..50 {
            app.apply(Action::PageDown);
        }
        assert_eq!(app.references_selected(), len - 1);
        let text = render_text(&app, 100, 24);
        // Auto-scroll brings the last entries into view when selected.
        assert!(text.contains("Ferrocene") || text.contains("Ferrous Systems"));
        app.apply(Action::PageUp);
        assert!(app.references_selected() < len - 1);
        app.apply(Action::ScrollUp);
        assert!(app.references_selected() < len - 1);
    }

    #[test]
    fn references_library_search_detail_and_copy_status_render() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleReferences);
        app.apply(Action::OpenReferenceSearch);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Search:"));
        assert!(text.contains("Enter apply"));
        for ch in "embedded rust book".chars() {
            app.apply(Action::ReferenceSearchChar(ch));
        }
        let text = render_text(&app, 120, 36);
        assert!(text.contains("embedded rust book"));
        assert!(text.contains("matches"));
        app.apply(Action::ReferenceSearchSubmit);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Search results:"));
        assert!(text.contains("The Embedded Rust Book"));
        assert!(text.contains("docs.rust-embedded.org/book"));
        app.apply(Action::OpenReferenceDetail);
        assert!(app.references_detail_open());
        let text = render_text(&app, 120, 36);
        assert!(text.contains("URL"));
        assert!(text.contains("copy URL"));
        app.apply(Action::CopyReferenceUrl);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("OSC 52"));
        assert!(text.contains("URL copied"));
        assert_eq!(
            app.take_copy_request().as_deref(),
            Some("https://docs.rust-embedded.org/book/")
        );
        app.apply(Action::CloseReferenceDetail);
        assert!(!app.references_detail_open());
        assert!(app.references_open());
    }

    #[test]
    fn references_library_no_color_and_small_sizes_do_not_panic() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleReferences);
        let theme = Theme::no_color();
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw_with_theme(f, &app, &theme)).unwrap();
        let buffer = terminal.backend().buffer();
        for cell in buffer.content() {
            let style = cell.style();
            assert!(!matches!(
                style.fg,
                Some(Color::Rgb(..)) | Some(Color::Indexed(_))
            ));
            assert!(!matches!(
                style.bg,
                Some(Color::Rgb(..)) | Some(Color::Indexed(_))
            ));
        }
        let _ = render_text(&app, 44, 10);
        let _ = render_text(&app, 20, 8);
    }

    #[test]
    fn progress_history_and_due_label_render() {
        use crate::progress::ProgressStore;
        let mut app = sample_app(StudyMode::Solo);
        let key = ProgressStore::key_for_card(&app.cards()[0]);
        let mut store = ProgressStore::new();
        store.record(&key, Rating::Good, 1_000); // due in 3 days
        app.set_progress(store);
        app.set_now_unix(1_000);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("due in 3d"));
        app.apply(Action::Reveal);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Seen 1×"));
        assert!(text.contains("last Good"));
        assert!(text.contains("+8d"));
    }

    #[test]
    fn long_content_scrolls_with_scrollbar_and_wraps() {
        let cards = vec![Card {
            front: "Q ".repeat(120),
            back: "A ".repeat(600),
            source: "embedded-questions".into(),
        }];
        let mut app = QuizApp::new(cards, false);
        app.apply(Action::Reveal);
        let text = render_text(&app, 100, 28);
        assert!(text.contains("Answer") || text.contains("ANSWER"));
        app.apply(Action::PageDown);
        let _ = render_text(&app, 100, 28);
    }

    #[test]
    fn projects_browser_and_detail_render_with_hints() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleProjects);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("200-Project Master Catalogue"));
        assert!(text.contains("0/200 submitted"));
        assert!(text.contains("All (200)"));

        // Switch to Tier 1 and search "redis".
        app.apply(Action::NextCategory);
        app.apply(Action::NextCategory);
        app.apply(Action::OpenSearch);
        for c in "redis".chars() {
            app.apply(Action::SearchChar(c));
        }
        app.apply(Action::SearchSubmit);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Mini-Redis"));

        // Open detail and cycle progressive hints (scroll down or tall viewport).
        app.apply(Action::OpenDetail);
        let text = render_text(&app, 120, 60);
        assert!(text.contains("Hints are hidden"));
        assert!(text.contains("pgrade init --project 05"));
        app.apply(Action::CycleProjectHint);
        let text = render_text(&app, 120, 60);
        assert!(text.contains("Hint 1:"));
        assert!(text.contains("hints (1/3)"));
        app.apply(Action::CopyProjectCommand);
        assert_eq!(
            app.take_copy_request().as_deref(),
            Some("./catalogue/project_grader/pgrade init --project 05")
        );
    }

    #[test]
    fn primers_browser_and_markdown_reader_render() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::TogglePrimers);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Articles & Primers Reader"));
        assert!(text.contains("0/18 read"));
        assert!(text.contains("LeetCode & Problem-Solving"));

        // Search for "sprague-grundy" and open reader.
        app.apply(Action::OpenSearch);
        for c in "sprague-grundy".chars() {
            app.apply(Action::SearchChar(c));
        }
        app.apply(Action::SearchSubmit);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("Puzzles, Invariants"));
        assert!(text.contains("hits"));
        app.apply(Action::OpenDetail);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("UNREAD"));
        assert!(text.contains("Line 1/"));
        app.apply(Action::ToggleArticleRead);
        assert_eq!(app.read_article_count(), 1);
        let text = render_text(&app, 120, 36);
        assert!(text.contains("READ ✓"));
        app.apply(Action::NextArticleMatch);
        assert!(app.primers_scroll() > 0 || app.status().contains("Match at line"));
    }

    #[test]
    fn new_views_safe_on_tiny_and_no_color_terminals() {
        let mut app = sample_app(StudyMode::Solo);
        app.apply(Action::ToggleProjects);
        let _ = render_text_with(&app, 24, 8, &Theme::no_color());
        let _ = render_text_with(&app, 100, 24, &Theme::no_color());
        app.apply(Action::TogglePrimers);
        let _ = render_text_with(&app, 24, 8, &Theme::no_color());
        let _ = render_text_with(&app, 100, 24, &Theme::no_color());
        app.apply(Action::OpenDetail);
        let _ = render_text_with(&app, 100, 24, &Theme::no_color());
    }
}
