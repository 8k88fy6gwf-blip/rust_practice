//! Renders the quiz TUI into SVG "terminal screenshots" using ratatui's TestBackend.
//! Run from tools/quiz_cli: `cargo run --example screenshots` (writes screenshots/*.svg).

use quiz_cli::app::{Action, StudyMode};
use quiz_cli::progress::ProgressStore;
use quiz_cli::{tui, Card, QuizApp, Rating, Theme};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;
use std::fmt::Write as _;
use std::path::Path;

const WIDTH: u16 = 120;
const HEIGHT: u16 = 34;
const CELL_W: f32 = 8.4;
const CELL_H: f32 = 18.0;
const TOP_BAR: f32 = 28.0;

fn sample_cards() -> Vec<Card> {
    vec![
        Card {
            front: "What is ownership?".into(),
            back: "Each value has exactly one owner; moving transfers it and invalidates the source.".into(),
            source: "questions".into(),
        },
        Card {
            front: "What is PID windup?".into(),
            back: "Integral accumulates during actuator saturation, causing overshoot; fix with conditional integration/clamping.".into(),
            source: "embedded-questions".into(),
        },
        Card {
            front: "Explain DMA lifetimes.".into(),
            back: "Buffers must be static/aligned and owned by DMA; cache maintenance is needed on cached MCUs.".into(),
            source: "embedded-questions".into(),
        },
    ]
}

fn app_for(mode: StudyMode) -> QuizApp {
    let mut app = QuizApp::with_mode(sample_cards(), mode);
    app.set_source_label("embedded-questions");
    app.set_elapsed(372);
    app.set_now_unix(1_000_000);
    app
}

fn render(app: &QuizApp) -> Buffer {
    let backend = TestBackend::new(WIDTH, HEIGHT);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal
        .draw(|frame| tui::draw_with_theme(frame, app, &Theme::true_color()))
        .expect("draw");
    terminal.backend().buffer().clone()
}

fn color_hex(c: Option<Color>, default: &str) -> String {
    match c.unwrap_or(Color::Reset) {
        Color::Reset => default.to_string(),
        Color::Black => "#0b1020".to_string(),
        Color::Red => "#f7768e".to_string(),
        Color::Green => "#73da9e".to_string(),
        Color::Yellow => "#f0c674".to_string(),
        Color::Blue => "#7aa2f7".to_string(),
        Color::Magenta => "#ff89d6".to_string(),
        Color::Cyan => "#7dcfff".to_string(),
        Color::Gray => "#94a3b8".to_string(),
        Color::DarkGray => "#475569".to_string(),
        Color::White => "#f8fafc".to_string(),
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Indexed(i) => format!(
            "#{:02x}{:02x}{:02x}",
            (i * 37) % 200 + 30,
            (i * 73) % 200 + 30,
            (i * 109) % 200 + 30
        ),
        _ => default.to_string(),
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn buffer_to_svg(buf: &Buffer) -> String {
    let width = f32::from(WIDTH) * CELL_W;
    let height = f32::from(HEIGHT) * CELL_H + TOP_BAR;
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0}" height="{height:.0}" viewBox="0 0 {width:.0} {height:.0}">"#
    );
    svg.push_str("<defs><filter id=\"shadow\" x=\"-10%\" y=\"-10%\" width=\"120%\" height=\"120%\"><feDropShadow dx=\"0\" dy=\"3\" stdDeviation=\"6\" flood-opacity=\"0.35\"/></filter></defs>\n");
    let _ = writeln!(
        svg,
        r##"<rect x="0" y="0" width="{width:.0}" height="{height:.0}" rx="10" fill="#0b1020"/>"##
    );
    let _ = writeln!(
        svg,
        r##"<rect x="0" y="0" width="{width:.0}" height="{TOP_BAR:.0}" fill="#1e2438"/>"##
    );
    // Window controls + title
    svg.push_str(r##"<circle cx="18" cy="14" r="5" fill="#f7768e"/><circle cx="34" cy="14" r="5" fill="#f0c674"/><circle cx="50" cy="14" r="5" fill="#73da9e"/>"##);
    let _ = writeln!(
        svg,
        r##"<text x="70" y="19" fill="#94a3b8" font-family="'JetBrains Mono','Fira Code',monospace" font-size="12">quiz_cli — Rust Practice study workspace</text>"##
    );
    // Background cells (badges/cards/modal surfaces)
    for y in 0..HEIGHT {
        let mut x = 0u16;
        while x < WIDTH {
            let bg = buf.cell((x, y)).and_then(|c| c.style().bg);
            if bg.is_none() || matches!(bg, Some(Color::Reset)) {
                x += 1;
                continue;
            }
            let start = x;
            let hex = color_hex(bg, "#0b1020");
            while x < WIDTH
                && buf
                    .cell((x, y))
                    .is_some_and(|c| color_hex(c.style().bg, "#0b1020") == hex)
            {
                x += 1;
            }
            let rx = f32::from(start) * CELL_W;
            let ry = TOP_BAR + f32::from(y) * CELL_H;
            let rw = f32::from(x - start) * CELL_W;
            let _ = writeln!(
                svg,
                r##"<rect x="{rx:.1}" y="{ry:.1}" width="{rw:.1}" height="{CELL_H:.1}" fill="{hex}"/>"##
            );
        }
    }
    // Text runs per row grouped by foreground style
    for y in 0..HEIGHT {
        let base_y = TOP_BAR + f32::from(y + 1) * CELL_H - 4.5;
        let mut x = 0u16;
        while x < WIDTH {
            let Some(cell) = buf.cell((x, y)) else {
                x += 1;
                continue;
            };
            let style = cell.style();
            let fg = color_hex(style.fg, "#e5e7eb");
            let bold = style.add_modifier.contains(Modifier::BOLD);
            let italic = style.add_modifier.contains(Modifier::ITALIC);
            let underline = style.add_modifier.contains(Modifier::UNDERLINED);
            let start = x;
            let mut text = String::new();
            x += 1;
            text.push_str(cell.symbol());
            while x < WIDTH {
                let Some(next) = buf.cell((x, y)) else { break };
                let ns = next.style();
                if color_hex(ns.fg, "#e5e7eb") != fg
                    || ns.add_modifier.contains(Modifier::BOLD) != bold
                    || ns.add_modifier.contains(Modifier::ITALIC) != italic
                    || ns.add_modifier.contains(Modifier::UNDERLINED) != underline
                {
                    break;
                }
                text.push_str(next.symbol());
                x += 1;
            }
            let trimmed = text.trim_end();
            if trimmed.is_empty() {
                continue;
            }
            let rx = f32::from(start) * CELL_W;
            let weight = if bold { "700" } else { "400" };
            let style_attr = if italic { " font-style=\"italic\"" } else { "" };
            let deco = if underline {
                " text-decoration=\"underline\""
            } else {
                ""
            };
            let _ = writeln!(
                svg,
                r##"<text x="{rx:.1}" y="{base_y:.1}" fill="{fg}" font-family="'JetBrains Mono','Fira Code',monospace" font-size="13.5" font-weight="{weight}" xml:space="preserve"{style_attr}{deco}>{}</text>"##,
                xml_escape(trimmed)
            );
        }
    }
    svg.push_str("</svg>\n");
    svg
}

fn write_screen(dir: &Path, name: &str, app: &QuizApp) -> std::io::Result<()> {
    let buf = render(app);
    std::fs::write(dir.join(format!("{name}.svg")), buffer_to_svg(&buf))
}

fn main() -> std::io::Result<()> {
    let dir = Path::new("screenshots");
    std::fs::create_dir_all(dir)?;

    // 1. Question screen (fresh solo session)
    let mut question = app_for(StudyMode::Solo);
    question.set_elapsed(42);
    write_screen(dir, "question", &question)?;

    // 2. Revealed screen with prior spaced-repetition history
    let mut revealed = app_for(StudyMode::Solo);
    let mut store = ProgressStore::new();
    let key = ProgressStore::key_for_card(&revealed.cards()[0]);
    store.record(&key, Rating::Good, 0);
    revealed.set_progress(store);
    revealed.set_now_unix(1_000_000);
    revealed.apply(Action::Reveal);
    write_screen(dir, "revealed", &revealed)?;

    // 3. Summary screen (pair study example)
    let mut summary = app_for(StudyMode::Pair);
    summary.apply(Action::Reveal);
    summary.apply(Action::ToggleBookmark);
    summary.apply(Action::Rate(Rating::Easy));
    summary.apply(Action::Reveal);
    summary.apply(Action::Rate(Rating::Hard));
    summary.apply(Action::Reveal);
    summary.apply(Action::Rate(Rating::Good));
    write_screen(dir, "summary", &summary)?;

    // 4. References library (Embedded Rust & robotics category)
    let mut library = app_for(StudyMode::Solo);
    library.apply(Action::ToggleReferences);
    let embedded_idx = quiz_cli::references::categories()
        .iter()
        .position(|c| c.title.contains("Embedded"))
        .unwrap_or(0);
    while library.references_category() != embedded_idx {
        library.apply(Action::NextCategory);
    }
    write_screen(dir, "references", &library)?;

    // 5. Search + detail view
    let mut detail = app_for(StudyMode::Solo);
    detail.apply(Action::ToggleReferences);
    detail.apply(Action::OpenReferenceSearch);
    for ch in "embedded rust book".chars() {
        detail.apply(Action::ReferenceSearchChar(ch));
    }
    detail.apply(Action::ReferenceSearchSubmit);
    detail.apply(Action::OpenReferenceDetail);
    write_screen(dir, "reference_detail", &detail)?;

    // 6. Projects Catalogue browser + detail
    let mut projects = app_for(StudyMode::Solo);
    projects.apply(Action::ToggleProjects);
    write_screen(dir, "projects", &projects)?;

    let mut proj_detail = app_for(StudyMode::Solo);
    proj_detail.apply(Action::ToggleProjects);
    proj_detail.apply(Action::OpenSearch);
    for ch in "raft".chars() {
        proj_detail.apply(Action::SearchChar(ch));
    }
    proj_detail.apply(Action::SearchSubmit);
    proj_detail.apply(Action::OpenDetail);
    proj_detail.apply(Action::CycleProjectHint);
    write_screen(dir, "project_detail", &proj_detail)?;

    // 7. Articles & Primers browser + Markdown reader
    let mut primers = app_for(StudyMode::Solo);
    primers.apply(Action::TogglePrimers);
    write_screen(dir, "primers", &primers)?;

    let mut reader = app_for(StudyMode::Solo);
    reader.apply(Action::TogglePrimers);
    reader.apply(Action::NextCategory);
    reader.apply(Action::NextCategory);
    reader.apply(Action::NextCategory);
    reader.apply(Action::OpenDetail);
    reader.apply(Action::ToggleArticleRead);
    write_screen(dir, "primer_reader", &reader)?;

    // 8. Help overlay
    let mut help = app_for(StudyMode::Solo);
    help.apply(Action::ToggleHelp);
    write_screen(dir, "help", &help)?;

    println!("wrote SVG screenshots to {}", dir.display());
    Ok(())
}
