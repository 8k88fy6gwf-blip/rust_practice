//! Study TUI + plain fallback for the Rust/embedded quiz banks.
//!
//! Features: solo quiz with 4-level self-assessment (Again/Hard/Good/Easy),
//! exam reading mode, hot-seat Pair Study (teams alternate), bookmarks, review
//! queue, streaks, timer, custom Markdown decks, and Markdown report export.

use quiz_cli::{
    build_session, catalogue, load_deck_file, report::render_report, shuffle, tui, Action, Card,
    ColorMode, Phase, ProgressStore, QuizApp, Rating, StudyMode, Theme,
};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const REPORT_DEFAULT: &str = "quiz_report.md";

fn print_help() {
    println!(
        r#"quiz_cli — Rust practice study workspace (ratatui TUI + plain mode)

USAGE:
  quiz_cli [OPTIONS]

OPTIONS:
  --source <name>   questions | cards | embedded-questions | embedded-cards | embedded |
                    catalogue-questions | catalogue-cards | catalogue | all (default: all)
  --view <name>     Initial TUI workspace: study | projects | primers | refs (default: study)
  --count <N>       Limit number of cards (0 = all)
  --seed <S>        Deterministic shuffle seed (default: time-based)
  --exam            Exam/reading mode: reveal answers without self-grading
  --pair            Pair Study: two teams alternate cards, scores & winner
  --deck <FILE>     Load a custom Markdown deck (Q&A <details> and/or table cards); repeatable
                    (when given, replaces --source built-in banks)
  --export <FILE>   Write a Markdown session report (also Summary key e)
  --progress <FILE> Spaced-repetition progress JSON (default: XDG data dir / ~/.local/share/quiz_cli/progress.json)
  --no-progress     Do not load or save progress
  --due             Study only seen cards whose review is due (uses saved progress)
  --weakest         Study your weakest previously-seen cards first (lowest accuracy)
  --plain           Line-based plain text mode (stdin/stdout)
  --tui             Force TUI mode (requires a terminal)
  --color <mode>    auto | always | never | truecolor | 256 | 16 (default: auto)
                    Respects NO_COLOR/COLORTERM/TERM in auto; never is color-free
  --no-color        Alias for --color never
  -h, --help        Show this help

Design notes & research synthesis: tools/quiz_cli/DESIGN.md

TUI KEYS:
  Enter / Space     Reveal answer · next card (exam mode)
  1 / 2 / 3 / 4     Grade recall: Again · Hard · Good · Easy
  y / n             Quick aliases: Good / Again
  b                 Bookmark current card for review
  p                 Open the 200-Project Master Catalogue browser
  d                 Open the Articles & Primers Reader (CS, LC, puzzles, theory, systems)
  l                 Open the Rust References library (curated links)
  T                 Cycle theme tier (TrueColor / ANSI-256 / ANSI-16 / NO_COLOR)
  ↑/k, ↓/j          Scroll/select; PgUp/PgDn page; g/G top/bottom (browsers/readers)
  ?                 Toggle help overlay
  Projects: ←/→     Tier; ↑/↓ select; Enter detail; / search; h cycle Hint 1–3; y copy init cmd
  Primers: ←/→      Category; ↑/↓ select; Enter read; / full-text search; n/N match; m mark read
  Library: ←/→      Previous/next category; ↑/↓ select; Enter detail
  Library: /        Search all references; y copies URL (OSC 52) in detail
  Library: Esc      Clear search / return / close; l closes library
  Summary: r        Review missed + bookmarked cards
  Summary: a        Restart full deck
  Summary: e        Export Markdown report
  q / Esc           Quit

SOURCES:
  questions           Rust interview Q&A (interview/QUESTIONS.md)
  cards               Algorithm/Rust flashcards (leetcode/FLASHCARDS.md)
  embedded-questions  Embedded Rust & robotics Q&A (embedded/QUESTIONS.md)
  embedded-cards      Embedded Rust & robotics flashcards (embedded/FLASHCARDS.md)
  embedded            Both embedded/robotics banks
  catalogue-questions 200-Project Master Catalogue Q&A (catalogue/QUESTIONS.md)
  catalogue-cards     200-Project Master Catalogue flashcards (catalogue/FLASHCARDS.md)
  catalogue           Both catalogue banks
  all                 Every bank combined (default)

CUSTOM DECKS:
  Create a Markdown file with Q&A blocks or table rows and share it with a group:

    <details><summary>Question?</summary>
    Answer.
    </details>

    | Front | Back |
    |---|---|
    | Question? | Answer. |

  Run: quiz_cli --deck study_group.md --pair --export our_session.md

EXAMPLES:
  quiz_cli --source embedded-questions --count 15 --seed 7
  quiz_cli --source embedded-cards --exam --count 30
  quiz_cli --deck example_deck.md --pair --export report.md
  quiz_cli --source all --count 20 --plain
"#
    );
}

fn map_key(
    code: crossterm::event::KeyCode,
    modifiers: crossterm::event::KeyModifiers,
    app: &QuizApp,
) -> Option<Action> {
    use crossterm::event::KeyCode;
    if app.help_visible() {
        return Some(match code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') | KeyCode::Char(' ') => {
                Action::Cancel
            }
            _ => Action::Cancel,
        });
    }
    if app.projects_open() {
        if app.projects_search_active() {
            return Some(match code {
                KeyCode::Esc => Action::SearchCancel,
                KeyCode::Enter => Action::SearchSubmit,
                KeyCode::Backspace => Action::SearchBackspace,
                KeyCode::Char('u' | 'U')
                    if modifiers.contains(crossterm::event::KeyModifiers::CONTROL) =>
                {
                    Action::ClearSearch
                }
                KeyCode::Char(c)
                    if !modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                        && !modifiers.contains(crossterm::event::KeyModifiers::ALT) =>
                {
                    Action::SearchChar(c)
                }
                _ => return None,
            });
        }
        if app.projects_detail_open() {
            return Some(match code {
                KeyCode::Char('h') | KeyCode::Char('H') => Action::CycleProjectHint,
                KeyCode::Char('y') | KeyCode::Char('Y') => Action::CopyProjectCommand,
                KeyCode::Esc | KeyCode::Backspace => Action::CloseDetail,
                KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
                KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
                KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
                KeyCode::Char('s') | KeyCode::Char('S') => Action::GoStudy,
                KeyCode::Char('T') => Action::CycleTheme,
                KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
                KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
                KeyCode::PageUp => Action::PageUp,
                KeyCode::PageDown => Action::PageDown,
                KeyCode::Char('g') | KeyCode::Home => Action::JumpTop,
                KeyCode::Char('G') | KeyCode::End => Action::JumpBottom,
                KeyCode::Char('?') => Action::ToggleHelp,
                KeyCode::Char('q') => Action::Quit,
                _ => return None,
            });
        }
        return Some(match code {
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('s') | KeyCode::Char('S') => Action::GoStudy,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Esc => Action::Cancel,
            KeyCode::Char('/') => Action::OpenSearch,
            KeyCode::Enter => Action::OpenDetail,
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('[') => Action::PrevCategory,
            KeyCode::Right | KeyCode::Tab | KeyCode::Char(']') => Action::NextCategory,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('g') | KeyCode::Home => Action::JumpTop,
            KeyCode::Char('G') | KeyCode::End => Action::JumpBottom,
            KeyCode::Backspace if !app.projects_query().is_empty() => Action::ClearSearch,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') => Action::Quit,
            _ => return None,
        });
    }
    if app.primers_open() {
        if app.primers_search_active() {
            return Some(match code {
                KeyCode::Esc => Action::SearchCancel,
                KeyCode::Enter => Action::SearchSubmit,
                KeyCode::Backspace => Action::SearchBackspace,
                KeyCode::Char('u' | 'U')
                    if modifiers.contains(crossterm::event::KeyModifiers::CONTROL) =>
                {
                    Action::ClearSearch
                }
                KeyCode::Char(c)
                    if !modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                        && !modifiers.contains(crossterm::event::KeyModifiers::ALT) =>
                {
                    Action::SearchChar(c)
                }
                _ => return None,
            });
        }
        if app.primers_reader_open() {
            return Some(match code {
                KeyCode::Char('m') | KeyCode::Char('M') => Action::ToggleArticleRead,
                KeyCode::Char('n') => Action::NextArticleMatch,
                KeyCode::Char('N') => Action::PrevArticleMatch,
                KeyCode::Esc | KeyCode::Backspace => Action::CloseDetail,
                KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
                KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
                KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
                KeyCode::Char('s') | KeyCode::Char('S') => Action::GoStudy,
                KeyCode::Char('T') => Action::CycleTheme,
                KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
                KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
                KeyCode::PageUp => Action::PageUp,
                KeyCode::PageDown => Action::PageDown,
                KeyCode::Char(' ') => Action::PageDown,
                KeyCode::Char('g') | KeyCode::Home => Action::JumpTop,
                KeyCode::Char('G') | KeyCode::End => Action::JumpBottom,
                KeyCode::Char('?') => Action::ToggleHelp,
                KeyCode::Char('q') => Action::Quit,
                _ => return None,
            });
        }
        return Some(match code {
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('s') | KeyCode::Char('S') => Action::GoStudy,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Char('m') | KeyCode::Char('M') => Action::ToggleArticleRead,
            KeyCode::Esc => Action::Cancel,
            KeyCode::Char('/') => Action::OpenSearch,
            KeyCode::Enter => Action::OpenDetail,
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('[') => Action::PrevCategory,
            KeyCode::Right | KeyCode::Tab | KeyCode::Char(']') => Action::NextCategory,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('g') | KeyCode::Home => Action::JumpTop,
            KeyCode::Char('G') | KeyCode::End => Action::JumpBottom,
            KeyCode::Backspace if !app.primers_query().is_empty() => Action::ClearSearch,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') => Action::Quit,
            _ => return None,
        });
    }
    if app.references_open() {
        if app.references_search_active() {
            return Some(match code {
                KeyCode::Esc => Action::ReferenceSearchCancel,
                KeyCode::Enter => Action::ReferenceSearchSubmit,
                KeyCode::Backspace => Action::ReferenceSearchBackspace,
                KeyCode::Char('u' | 'U')
                    if modifiers.contains(crossterm::event::KeyModifiers::CONTROL) =>
                {
                    Action::ClearReferenceSearch
                }
                KeyCode::Char(c)
                    if !modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                        && !modifiers.contains(crossterm::event::KeyModifiers::ALT) =>
                {
                    Action::ReferenceSearchChar(c)
                }
                _ => return None,
            });
        }
        if app.references_detail_open() {
            return Some(match code {
                KeyCode::Char('y') | KeyCode::Char('Y') => Action::CopyReferenceUrl,
                KeyCode::Esc | KeyCode::Enter | KeyCode::Backspace | KeyCode::Char('l' | 'L') => {
                    Action::CloseReferenceDetail
                }
                KeyCode::Char('?') => Action::ToggleHelp,
                KeyCode::Char('q') => Action::Quit,
                _ => return None,
            });
        }
        return Some(match code {
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Esc => Action::Cancel,
            KeyCode::Char('/') => Action::OpenReferenceSearch,
            KeyCode::Enter => Action::OpenReferenceDetail,
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('[') => Action::PrevCategory,
            KeyCode::Right | KeyCode::Tab | KeyCode::Char(']') => Action::NextCategory,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Backspace if !app.references_query().is_empty() => {
                Action::ClearReferenceSearch
            }
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') => Action::Quit,
            _ => return None,
        });
    }
    match app.phase() {
        Phase::Question => Some(match code {
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right => Action::Reveal,
            KeyCode::Char('b') | KeyCode::Char('B') => Action::ToggleBookmark,
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Revealed if app.is_exam() => Some(match code {
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right => Action::Next,
            KeyCode::Char('b') | KeyCode::Char('B') => Action::ToggleBookmark,
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Revealed => Some(match code {
            KeyCode::Char('1') | KeyCode::Char('n') | KeyCode::Char('N') => {
                Action::Rate(Rating::Again)
            }
            KeyCode::Char('2') => Action::Rate(Rating::Hard),
            KeyCode::Char('3') | KeyCode::Char('y') | KeyCode::Char('Y') => {
                Action::Rate(Rating::Good)
            }
            KeyCode::Char('4') => Action::Rate(Rating::Easy),
            KeyCode::Char('b') | KeyCode::Char('B') => Action::ToggleBookmark,
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Summary => Some(match code {
            KeyCode::Char('r') | KeyCode::Char('R') => Action::ReviewMissed,
            KeyCode::Char('a') | KeyCode::Char('A') => Action::Restart,
            KeyCode::Char('e') | KeyCode::Char('E') => Action::RequestExport,
            KeyCode::Char('p') | KeyCode::Char('P') => Action::ToggleProjects,
            KeyCode::Char('d') | KeyCode::Char('D') => Action::TogglePrimers,
            KeyCode::Char('l') | KeyCode::Char('L') => Action::ToggleReferences,
            KeyCode::Char('T') => Action::CycleTheme,
            KeyCode::Enter | KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            _ => return None,
        }),
    }
}

fn save_report(app: &QuizApp, path: &Path) -> io::Result<()> {
    std::fs::write(path, render_report(app))
}

fn handle_export(app: &mut QuizApp, export_path: Option<&Path>) -> io::Result<()> {
    if app.take_export_request() {
        let path = export_path
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(REPORT_DEFAULT));
        match save_report(app, &path) {
            Ok(()) => app.set_status(format!("Report saved to {}", path.display())),
            Err(e) => app.set_status(format!("Export failed: {e}")),
        }
    }
    Ok(())
}

fn copy_osc52(text: &str) -> io::Result<()> {
    let b64 = quiz_cli::references::base64_encode(text.as_bytes());
    let seq = format!("\x1b]52;c;{b64}\x1b\\");
    let mut out = io::stdout();
    out.write_all(seq.as_bytes())?;
    out.flush()
}

fn handle_copy(app: &mut QuizApp) {
    if let Some(url) = app.take_copy_request() {
        if let Err(e) = copy_osc52(&url) {
            app.set_status(format!("Clipboard copy failed: {e}"));
        }
    }
}

fn persist_progress(app: &mut QuizApp, path: Option<&Path>) -> io::Result<()> {
    if app.take_progress_dirty() {
        if let Some(path) = path {
            app.progress().save(path)?;
        }
    }
    Ok(())
}

fn run_tui(
    mut app: QuizApp,
    export_path: Option<&Path>,
    mut theme: Theme,
    progress_path: Option<&Path>,
) -> io::Result<()> {
    let mut terminal = ratatui::try_init()?;
    let start = Instant::now();
    let now_base = app.now_unix();
    let result = (|| -> io::Result<()> {
        // Redraw only on input/status/resize or when the elapsed-second display ticks.
        let mut dirty = true;
        let mut last_sec = u64::MAX;
        loop {
            let sec = start.elapsed().as_secs();
            app.set_elapsed(sec);
            app.set_now_unix(now_base.saturating_add(sec));
            if app.should_quit() {
                break;
            }
            if dirty || sec != last_sec {
                terminal.draw(|frame| tui::draw_with_theme(frame, &app, &theme))?;
                last_sec = sec;
                dirty = false;
            }
            if crossterm::event::poll(Duration::from_millis(100))? {
                match crossterm::event::read()? {
                    crossterm::event::Event::Key(key)
                        if key.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        if let Some(action) = map_key(key.code, key.modifiers, &app) {
                            app.apply(action);
                            if app.take_cycle_theme_request() {
                                theme = theme.next_tier();
                                app.set_status(format!("Theme: {}", theme.name));
                            }
                            handle_export(&mut app, export_path)?;
                            handle_copy(&mut app);
                            if let Err(e) = persist_progress(&mut app, progress_path) {
                                app.set_status(format!("Progress save failed: {e}"));
                            }
                            dirty = true;
                        }
                    }
                    crossterm::event::Event::Resize(_, _) => dirty = true,
                    _ => {}
                }
            }
        }
        Ok(())
    })();
    ratatui::restore();
    result?;
    if let Err(e) = persist_progress(&mut app, progress_path) {
        eprintln!("failed to save progress: {e}");
    }
    if let Some(path) = export_path {
        save_report(&app, path)?;
        println!("Session report saved to {}", path.display());
    }
    Ok(())
}

fn read_line(input: &mut io::Lines<io::StdinLock<'_>>) -> Option<String> {
    match input.next() {
        Some(Ok(line)) => Some(line.trim().to_string()),
        _ => None,
    }
}

fn print_plain_summary(app: &QuizApp) {
    println!("\n── Summary ──");
    if app.is_exam() {
        println!(
            "Reviewed {} card(s) in exam mode (source: {}).",
            app.completed_count(),
            app.source_label()
        );
    } else {
        println!(
            "Score: {}/{} ({:.1}%)  best streak {}  time {}",
            app.score().correct,
            app.score().total,
            app.score().percent(),
            app.best_streak(),
            app.elapsed_formatted()
        );
        let counts = app.rating_counts();
        println!(
            "Ratings: Again {} · Hard {} · Good {} · Easy {}",
            counts[0], counts[1], counts[2], counts[3]
        );
        if app.is_pair() {
            for (i, team) in app.team_scores().iter().enumerate() {
                let name = if i == 0 { "Team A" } else { "Team B" };
                println!(
                    "{name}: {}/{} ({:.1}%)",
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
            println!("Winner: {winner}");
        }
    }
    let missed = app.missed_indices();
    if !missed.is_empty() {
        println!("Review these next:");
        for i in missed {
            if let Some(c) = app.cards().get(i) {
                let label = app
                    .ratings()
                    .get(i)
                    .and_then(|r| *r)
                    .map(Rating::label)
                    .unwrap_or("—");
                println!("  - [{label}] {}", c.front);
            }
        }
    }
    if app.bookmark_count() > 0 {
        println!("Bookmarked:");
        for i in app.bookmarked_indices() {
            if let Some(c) = app.cards().get(i) {
                println!("  ★ {}", c.front);
            }
        }
    }
}

fn run_plain(app: &mut QuizApp, progress_path: Option<&Path>) {
    let stdin = io::stdin();
    let mut input = stdin.lock().lines();
    let n = app.cards().len();
    println!(
        "Loaded {n} cards (source: {}, mode: {}).",
        app.source_label(),
        app.mode().label()
    );
    println!(
        "Keys: Enter reveal · 1 Again / 2 Hard / 3 Good / 4 Easy (y=3, n=1) · b bookmark · q quit\n"
    );

    'outer: loop {
        match app.phase() {
            Phase::Question => {
                let Some(card) = app.current().cloned() else {
                    break 'outer;
                };
                let team = if app.is_pair() {
                    format!(" [{}'s turn]", app.active_team_name())
                } else {
                    String::new()
                };
                println!(
                    "─ Card {}/{}{}{} ─",
                    app.index() + 1,
                    n,
                    team,
                    if app.is_bookmarked(app.index()) {
                        " ★"
                    } else {
                        ""
                    }
                );
                println!("Q: {}", card.front);
                print!("(Enter reveal, b bookmark, q quit) > ");
                let _ = io::stdout().flush();
                let Some(cmd) = read_line(&mut input) else {
                    app.apply(Action::Quit);
                    break 'outer;
                };
                match cmd.as_str() {
                    "q" => {
                        app.apply(Action::Quit);
                        break 'outer;
                    }
                    "b" => {
                        app.apply(Action::ToggleBookmark);
                        println!("({})\n", app.status());
                    }
                    _ => {
                        app.apply(Action::Reveal);
                    }
                }
            }
            Phase::Revealed => {
                let Some(card) = app.current().cloned() else {
                    break 'outer;
                };
                println!("A: {}", card.back);
                if app.is_exam() {
                    app.apply(Action::Next);
                    println!();
                    continue;
                }
                loop {
                    print!("Grade [1 Again · 2 Hard · 3 Good · 4 Easy] (y=Good, n=Again, b bookmark, q quit) > ");
                    let _ = io::stdout().flush();
                    let Some(cmd) = read_line(&mut input) else {
                        app.apply(Action::Quit);
                        break 'outer;
                    };
                    let action = match cmd.as_str() {
                        "1" | "n" | "N" => Some(Action::Rate(Rating::Again)),
                        "2" => Some(Action::Rate(Rating::Hard)),
                        "3" | "y" | "Y" => Some(Action::Rate(Rating::Good)),
                        "4" => Some(Action::Rate(Rating::Easy)),
                        "b" | "B" => {
                            app.apply(Action::ToggleBookmark);
                            println!("({})", app.status());
                            None
                        }
                        "q" => {
                            app.apply(Action::Quit);
                            break 'outer;
                        }
                        _ => {
                            println!("Please enter 1-4, y/n, b, or q.");
                            None
                        }
                    };
                    if let Some(action) = action {
                        app.apply(action);
                        if let Err(e) = persist_progress(app, progress_path) {
                            eprintln!("progress save failed: {e}");
                        }
                        println!();
                        break;
                    }
                }
            }
            Phase::Summary => break 'outer,
        }
    }
    print_plain_summary(app);
}

fn load_custom_decks(paths: &[PathBuf]) -> io::Result<(Vec<Card>, String)> {
    let mut cards = Vec::new();
    let mut names = Vec::new();
    for path in paths {
        let mut deck = load_deck_file(path)?;
        if deck.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("no cards parsed from {}", path.display()),
            ));
        }
        names.push(
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("deck")
                .to_string(),
        );
        cards.append(&mut deck);
    }
    let label = format!("custom deck(s): {}", names.join(", "));
    Ok((cards, label))
}

fn default_progress_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("quiz_cli").join("progress.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("quiz_cli")
                .join("progress.json");
        }
    }
    PathBuf::from("quiz_progress.json")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut source = "all".to_string();
    let mut count = 0usize;
    let mut seed = 0u64;
    let mut exam = false;
    let mut pair = false;
    let mut force_plain = false;
    let mut force_tui = false;
    let mut decks: Vec<PathBuf> = Vec::new();
    let mut export_path: Option<PathBuf> = None;
    let mut color_mode = ColorMode::Auto;
    let mut progress_path_arg: Option<PathBuf> = None;
    let mut no_progress = false;
    let mut due_filter = false;
    let mut weakest_filter = false;
    let mut initial_view = "study".to_string();

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--help" || arg == "-h" {
            print_help();
            return;
        } else if let Some(v) = arg.strip_prefix("--source=") {
            source = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--count=") {
            count = v.parse().unwrap_or(0);
        } else if let Some(v) = arg.strip_prefix("--seed=") {
            seed = v.parse().unwrap_or(0);
        } else if let Some(v) = arg.strip_prefix("--deck=") {
            decks.push(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--export=") {
            export_path = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--progress=") {
            progress_path_arg = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--view=") {
            initial_view = v.to_ascii_lowercase();
        } else if let Some(v) = arg.strip_prefix("--color=") {
            match ColorMode::parse(v) {
                Some(mode) => color_mode = mode,
                None => {
                    eprintln!(
                        "invalid --color value {v:?} (expected auto|always|never|truecolor|256|16)"
                    );
                    std::process::exit(2);
                }
            }
        } else if arg == "--source"
            || arg == "--count"
            || arg == "--seed"
            || arg == "--deck"
            || arg == "--export"
            || arg == "--color"
            || arg == "--progress"
            || arg == "--view"
        {
            if i + 1 < args.len() {
                i += 1;
                match arg.as_str() {
                    "--source" => source = args[i].clone(),
                    "--count" => count = args[i].parse().unwrap_or(0),
                    "--seed" => seed = args[i].parse().unwrap_or(0),
                    "--deck" => decks.push(PathBuf::from(&args[i])),
                    "--export" => export_path = Some(PathBuf::from(&args[i])),
                    "--progress" => progress_path_arg = Some(PathBuf::from(&args[i])),
                    "--view" => initial_view = args[i].to_ascii_lowercase(),
                    "--color" => match ColorMode::parse(&args[i]) {
                        Some(mode) => color_mode = mode,
                        None => {
                            eprintln!("invalid --color value {:?} (expected auto|always|never|truecolor|256|16)", args[i]);
                            std::process::exit(2);
                        }
                    },
                    _ => {}
                }
            }
        } else if arg == "--exam" {
            exam = true;
        } else if arg == "--pair" {
            pair = true;
        } else if arg == "--plain" {
            force_plain = true;
        } else if arg == "--tui" {
            force_tui = true;
        } else if arg == "--no-color" {
            color_mode = ColorMode::Never;
        } else if arg == "--no-progress" {
            no_progress = true;
        } else if arg == "--due" {
            due_filter = true;
        } else if arg == "--weakest" {
            weakest_filter = true;
        }
        i += 1;
    }

    if exam && pair {
        eprintln!("--exam and --pair cannot be combined");
        std::process::exit(2);
    }
    if due_filter && weakest_filter {
        eprintln!("--due and --weakest cannot be combined");
        std::process::exit(2);
    }

    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let time_seed = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
    };
    let progress_path = if no_progress {
        None
    } else {
        Some(progress_path_arg.unwrap_or_else(default_progress_path))
    };
    let store = progress_path
        .as_deref()
        .map(ProgressStore::load_or_default)
        .unwrap_or_default();

    let filtering_session = due_filter || weakest_filter;
    let mut session = if filtering_session {
        let candidates = if decks.is_empty() {
            build_session(&source, 0, 0)
        } else {
            match load_custom_decks(&decks) {
                Ok((cards, _)) => cards,
                Err(e) => {
                    eprintln!("failed to load deck: {e}");
                    std::process::exit(1);
                }
            }
        };
        let filtered: Vec<Card> = if due_filter {
            store
                .due_cards(&candidates, now_unix)
                .into_iter()
                .cloned()
                .collect()
        } else {
            store
                .weakest_cards(&candidates)
                .into_iter()
                .cloned()
                .collect()
        };
        if filtered.is_empty() {
            if due_filter {
                println!("No cards due for review right now. Try a normal session or --weakest.");
            } else {
                println!("No review history yet — complete a normal session first (progress is saved automatically).");
            }
            return;
        }
        filtered
    } else if decks.is_empty() {
        build_session(&source, count, seed)
    } else {
        match load_custom_decks(&decks) {
            Ok((mut cards, _)) => {
                if seed != 0 {
                    shuffle(&mut cards, seed);
                }
                if count > 0 && count < cards.len() {
                    cards.truncate(count);
                }
                cards
            }
            Err(e) => {
                eprintln!("failed to load deck: {e}");
                std::process::exit(1);
            }
        }
    };
    if session.is_empty() {
        if decks.is_empty() {
            eprintln!("no cards found for source {source}");
        } else {
            eprintln!("no cards found in deck file(s)");
        }
        std::process::exit(1);
    }
    if seed == 0 {
        shuffle(&mut session, time_seed());
    }
    if filtering_session && count > 0 && count < session.len() {
        session.truncate(count);
    }

    let mut source_label = if decks.is_empty() {
        source.clone()
    } else {
        let names: Vec<String> = decks
            .iter()
            .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(String::from))
            .collect();
        format!("custom: {}", names.join(" + "))
    };
    if due_filter {
        source_label.push_str(" · due");
    } else if weakest_filter {
        source_label.push_str(" · weakest");
    }
    let mode = if pair {
        StudyMode::Pair
    } else if exam {
        StudyMode::Exam
    } else {
        StudyMode::Solo
    };
    let mut app = QuizApp::with_mode(session, mode);
    app.set_source_label(source_label);
    app.set_progress(store);
    app.set_now_unix(now_unix);
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = if cwd.join("submissions/catalogue").exists() {
            Some(cwd)
        } else {
            cwd.parent()
                .and_then(Path::parent)
                .filter(|p| p.join("submissions/catalogue").exists())
                .map(Path::to_path_buf)
        };
        if let Some(root) = candidate {
            app.set_submitted_projects(catalogue::scan_submitted_projects(&root));
        }
    }
    match initial_view.as_str() {
        "projects" | "catalogue" => app.apply(Action::ToggleProjects),
        "primers" | "articles" | "docs" | "reader" => app.apply(Action::TogglePrimers),
        "refs" | "references" | "library" => app.apply(Action::ToggleReferences),
        _ => {}
    }

    let use_tui = if force_plain {
        false
    } else if force_tui {
        true
    } else {
        io::stdout().is_terminal()
    };

    if use_tui {
        let theme = Theme::resolve(color_mode);
        if let Err(err) = run_tui(app, export_path.as_deref(), theme, progress_path.as_deref()) {
            eprintln!("TUI error: {err}. Try --plain for line mode.");
            std::process::exit(1);
        }
    } else {
        run_plain(&mut app, progress_path.as_deref());
        if let Err(e) = persist_progress(&mut app, progress_path.as_deref()) {
            eprintln!("failed to save progress: {e}");
        }
        if let Some(path) = export_path.as_deref() {
            if let Err(e) = save_report(&app, path) {
                eprintln!("failed to write report: {e}");
                std::process::exit(1);
            }
            println!("Session report saved to {}", path.display());
        }
    }
}
