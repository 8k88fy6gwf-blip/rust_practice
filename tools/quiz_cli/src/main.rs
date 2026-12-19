//! Interactive quiz/mock runner with a polished ratatui TUI (and plain fallback).
//!
//! Usage:
//!   quiz_cli [--source questions|cards|embedded-questions|embedded-cards|embedded|all]
//!            [--count N] [--seed S] [--exam] [--plain|--tui] [--help]
//!
//! Default mode is the ratatui TUI when stdout is a terminal; use `--plain` for
//! line-based stdin/stdout operation (or when output is piped/non-interactive).
//!
//! TUI keys: Enter/Space reveal · y/n self-grade · arrows/PgUp/PgDn scroll ·
//! ? help · r restart (summary) · q/Esc quit.

use quiz_cli::{build_session, shuffle, tui, Action, Card, Phase, QuizApp, Score};
use std::io::{self, BufRead, IsTerminal, Write};
use std::time::Duration;

fn print_help() {
    println!(
        r#"quiz_cli — Rust practice quiz/flashcard runner (ratatui TUI + plain mode)

USAGE:
  quiz_cli [OPTIONS]

OPTIONS:
  --source <name>   questions | cards | embedded-questions | embedded-cards | embedded | all (default: all)
  --count <N>       Limit number of cards (0 = all)
  --seed <S>        Deterministic shuffle seed (default: time-based)
  --exam            Exam/reading mode: reveal answers without self-grading
  --plain           Line-based plain text mode (stdin/stdout)
  --tui             Force TUI mode (requires a terminal)
  -h, --help        Show this help

TUI KEYS:
  Enter / Space     Reveal answer · next card (exam mode)
  y / 1             Mark correct (quiz mode)
  n / 0             Mark missed (quiz mode)
  ↑/k, ↓/j          Scroll by one line
  PgUp / PgDn       Scroll by eight lines
  ?                 Toggle keyboard-shortcut overlay
  r                 Restart session from summary
  q / Esc           Quit

SOURCES:
  questions          Rust interview Q&A (interview/QUESTIONS.md)
  cards              Algorithm/Rust flashcards (leetcode/FLASHCARDS.md)
  embedded-questions Embedded Rust & robotics Q&A (embedded/QUESTIONS.md)
  embedded-cards     Embedded Rust & robotics flashcards (embedded/FLASHCARDS.md)
  embedded           Both embedded/robotics banks
  all                Every bank combined (default)

EXAMPLES:
  quiz_cli --source embedded-questions --count 15 --seed 7
  quiz_cli --source embedded-cards --exam --count 30
  quiz_cli --source all --count 20 --plain
"#
    );
}

fn map_key(code: crossterm::event::KeyCode, app: &QuizApp) -> Option<Action> {
    use crossterm::event::KeyCode;
    if app.help_visible() {
        return Some(match code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') | KeyCode::Char(' ') => {
                Action::Cancel
            }
            _ => Action::Cancel,
        });
    }
    match app.phase() {
        Phase::Question => Some(match code {
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right | KeyCode::Char('l') => {
                Action::Reveal
            }
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Revealed if app.is_exam() => Some(match code {
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right | KeyCode::Char('l') => {
                Action::Next
            }
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Revealed => Some(match code {
            KeyCode::Char('y' | 'Y' | '1') => Action::Correct,
            KeyCode::Char('n' | 'N' | '0') => Action::Wrong,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::PageUp,
            KeyCode::PageDown => Action::PageDown,
            KeyCode::Char('?') => Action::ToggleHelp,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => return None,
        }),
        Phase::Summary => Some(match code {
            KeyCode::Char('r' | 'R') => Action::Restart,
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

fn run_tui(mut app: QuizApp) -> io::Result<()> {
    let mut terminal = ratatui::try_init()?;
    let result = (|| -> io::Result<()> {
        loop {
            terminal.draw(|frame| tui::draw(frame, &app))?;
            if app.should_quit() {
                break;
            }
            if crossterm::event::poll(Duration::from_millis(100))? {
                if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                    if key.kind == crossterm::event::KeyEventKind::Press {
                        if let Some(action) = map_key(key.code, &app) {
                            app.apply(action);
                        }
                    }
                }
            }
        }
        Ok(())
    })();
    ratatui::restore();
    result
}

fn run_plain(session: &[Card], exam: bool, source: &str) {
    let stdin = io::stdin();
    let mut input = stdin.lock().lines();
    let mut score = Score::default();

    println!(
        "Loaded {} cards (source: {}, mode: {}). q/quit to stop.\n",
        session.len(),
        source,
        if exam { "exam" } else { "quiz" }
    );

    for (idx, card) in session.iter().enumerate() {
        let Card { front, back, .. } = card;
        println!("─ Card {}/{} ─", idx + 1, session.len());
        println!("Q: {front}");
        if exam {
            println!("A: {back}\n");
            continue;
        }
        println!("(press Enter to reveal, or type q to quit)");
        let Some(Ok(line)) = input.next() else { break };
        if line.trim().eq_ignore_ascii_case("q") {
            break;
        }
        println!("A: {back}");
        println!("Did you get it right? [y/n]");
        let Some(Ok(grade)) = input.next() else { break };
        if grade.trim().eq_ignore_ascii_case("q") {
            break;
        }
        let correct = grade.trim().eq_ignore_ascii_case("y");
        score.record(card, correct);
        println!();
    }

    if !exam && score.total > 0 {
        println!(
            "Score: {}/{} ({:.1}%)",
            score.correct,
            score.total,
            score.percent()
        );
        if !score.missed.is_empty() {
            println!("Review these next:");
            for m in &score.missed {
                println!("  - {m}");
            }
        }
        let _ = io::stdout().flush();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut source = "all".to_string();
    let mut count = 0usize;
    let mut seed = 0u64;
    let mut exam = false;
    let mut force_plain = false;
    let mut force_tui = false;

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
        } else if arg == "--source" || arg == "--count" || arg == "--seed" {
            if i + 1 < args.len() {
                i += 1;
                match arg.as_str() {
                    "--source" => source = args[i].clone(),
                    "--count" => count = args[i].parse().unwrap_or(0),
                    "--seed" => seed = args[i].parse().unwrap_or(0),
                    _ => {}
                }
            }
        } else if arg == "--exam" {
            exam = true;
        } else if arg == "--plain" {
            force_plain = true;
        } else if arg == "--tui" {
            force_tui = true;
        }
        i += 1;
    }

    let mut session = build_session(&source, count, seed);
    if session.is_empty() {
        eprintln!("no cards found for source {source}");
        std::process::exit(1);
    }
    if seed == 0 {
        // Time-based seed for non-deterministic order when user didn't pass one.
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        shuffle(&mut session, t);
    }

    let use_tui = if force_plain {
        false
    } else if force_tui {
        true
    } else {
        io::stdout().is_terminal()
    };

    if use_tui {
        let app = QuizApp::new(session, exam);
        if let Err(err) = run_tui(app) {
            eprintln!("TUI error: {err}. Try --plain for line mode.");
            std::process::exit(1);
        }
    } else {
        run_plain(&session, exam, &source);
    }
}
