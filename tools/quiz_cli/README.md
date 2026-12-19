# quiz_cli — Ratatui Quiz / Flashcard Runner

A polished terminal UI (TUI) built with `ratatui` + `crossterm` for the repository's Rust interview Q&A, algorithm flashcards, and embedded Rust & robotics banks. Parses Markdown banks at compile time via `include_str!` so the binary works from anywhere.

## Run

```bash
cd tools/quiz_cli
cargo test

# Launch the TUI (auto-detected when stdout is a terminal)
cargo run -- --source all --count 20 --seed 7

# Embedded Rust & robotics Q&A / flashcards
cargo run -- --source embedded-questions --count 15 --seed 7
cargo run -- --source embedded-cards --exam --count 30

# Plain line-based fallback (for piping / no TTY)
cargo run -- --source questions --count 10 --plain
```

## TUI features

- **Header & mode badge:** source tag, `QUIZ`/`EXAM` badge, live score percentage.
- **Progress gauge:** card position and answered count.
- **Question/Answer panels:** wrapped, scrollable long answers (`↑/k`, `↓/j`, `PgUp`, `PgDn`).
- **Self-grading:** `y`/`1` marks correct, `n`/`0` marks missed; moves to the next card (or summary).
- **Exam mode:** `Enter` reveals answer, `Enter` again advances without scoring.
- **Summary screen:** score percentage (color-coded), missed card list, `r` to restart, `Enter/q` to quit.
- **Help overlay:** `?` opens a centered keyboard-shortcut panel.
- **Terminal safety:** uses `ratatui::try_init()`/`restore()` (raw mode + alternate screen + panic hook); `q`/`Esc` exits cleanly; plain mode auto-selected when output is not a TTY.

### Keybindings

| Key | Action |
|---|---|
| `Enter` / `Space` | Reveal answer; next card in exam mode |
| `y` / `1` | Mark correct (quiz mode) |
| `n` / `0` | Mark missed (quiz mode) |
| `↑`/`k`, `↓`/`j` | Scroll content by one line |
| `PgUp` / `PgDn` | Scroll by eight lines |
| `?` | Toggle help overlay (`Esc`/`Enter`/`?` closes) |
| `r` | Restart session (summary screen) |
| `q` / `Esc` | Quit |

## Sources

- `questions` (`rust-questions`) — Rust interview Q&A (`interview/QUESTIONS.md`)
- `cards` (`rust-cards`) — algorithm/Rust flashcards (`leetcode/FLASHCARDS.md`)
- `embedded-questions` (`robotics-questions`) — embedded Rust & robotics Q&A (`embedded/QUESTIONS.md`, 40 cards)
- `embedded-cards` (`robotics-cards`) — embedded/robotics flashcards (`embedded/FLASHCARDS.md`, 66 cards)
- `embedded` (`robotics`) — both embedded/robotics banks
- `all` (default) — every bank combined

## Options

- `--source <name>`, `--count <N>`, `--seed <S>` (deterministic xorshift shuffle; time-based if omitted)
- `--exam` — reveal answers without self-grading
- `--plain` / `--tui` — force line-based or TUI mode
- `-h`, `--help` — full usage/keybinding help

## Implementation notes

- `src/lib.rs` — Markdown parsers, card banks, deterministic shuffle, `Score`, session builder.
- `src/app.rs` — TUI-independent state machine (`QuizApp`, `Phase`, `Action`): reveal/grade/advance/restart/scroll/help/quit, with unit tests.
- `src/tui.rs` — ratatui widgets/layout/theme (`draw`), tested with `TestBackend` for question, revealed, exam, summary, help, and tiny terminals.
- `src/main.rs` — CLI parsing, crossterm event loop/key mapping, TUI init/restore, plain fallback.
- **Tests:** 20 tests (parsers, sources, shuffle, score, app state machine, TUI rendering); run `cargo test`.
- **Extend it:** timed mock mode (`--minutes 45`) with countdown, export missed cards to Anki CSV, persist weighted confidence/miss counts, launch problem sets from `MOCK_SETS.md`, or add a charts view for score history.
