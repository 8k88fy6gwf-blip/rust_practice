# quiz_cli — Ratatui Study Workspace

A polished terminal study workspace built with `ratatui` + `crossterm` for the repository's Rust interview Q&A, algorithm flashcards, and embedded Rust & robotics banks. Parses Markdown banks at compile time via `include_str!` so the binary works from anywhere.

Design research, synthesis, plan review, and post-implementation review live in [`DESIGN.md`](DESIGN.md).

## Screenshots

Generated from the real ratatui widget tree via `cargo run --example screenshots` (TestBackend → SVG):

| Question | Revealed | Summary |
|---|---|---|
| ![Question screen](screenshots/question.svg) | ![Revealed answer screen](screenshots/revealed.svg) | ![Session summary](screenshots/summary.svg) |

| References library | Reference search/detail | Help overlay |
|---|---|---|
| ![References library](screenshots/references.svg) | ![Reference detail](screenshots/reference_detail.svg) | ![Help overlay](screenshots/help.svg) |

| 300-Project Catalogue | Project spec & progressive hints | Articles & Primers Reader |
|---|---|---|
| ![Projects Catalogue](screenshots/projects.svg) | ![Project detail](screenshots/project_detail.svg) | ![Primers Reader](screenshots/primer_reader.svg) |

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

## TUI features (study workspace)

- **Responsive layout:** wide terminals get a persistent **sidebar** (progress gauge, source/mode badges, team scores, answered/time/streak/bookmark/review-queue stats, study tips, quick keys, status); narrow terminals use a compact vertical layout; tiny terminals get a safe minimal view.
- **Header & badges:** brand, `QUIZ`/`EXAM`/`PAIR STUDY` badge, `QUESTION`/`ANSWER`/`SUMMARY` phase badge, card position, whose turn (pair), bookmark indicator.
- **4-level self-assessment (spaced-repetition style):** `1 Again`, `2 Hard`, `3 Good`, `4 Easy` with descriptions; `Again`/`Hard` cards automatically enter the **review queue**; streaks track successful recall (`Good`/`Easy`).
- **Bookmarks:** `b` toggles a bookmark; bookmarked cards also join the focused review pass.
- **Educational cues:** question panel prompts retrieval first; answer panel asks you to explain in your own words before grading; sidebar shows rotating study tips.
- **Pair Study (`--pair`):** hot-seat collaborative/competitive mode — Team A and Team B alternate cards with live per-team scores, turn indicators, and winner/tie summary. Great for study groups.
- **Custom community decks (`--deck FILE`):** load shared Markdown Q&A/table decks (see `example_deck.md`), repeatable across multiple files.
- **Review & restart:** summary `r` starts a focused session of missed + bookmarked cards; `a` restarts the full deck.
- **Session report export:** `--export FILE` and summary key `e` write a Markdown report (scores, rating breakdown, accuracy by source, team results, missed/bookmarked cards) to share with a group.
- **Summary analytics:** color-coded score, team results, self-assessment bar chart, accuracy by source, missed/bookmarked lists.
- **Timer & status messages:** elapsed mm:ss, transient status messages (bookmark/review/export).
- **300-Project Master Catalogue Browser (`p`):** browse all 300 projects across 9 tiers (`All`, `Tier 0`–`Tier 5`, `Tier God`, `LeetCode`, `Algorithms HoF`), live `/` search, live `submissions/catalogue/` completion detection (`[x]`/`[ ]`), scrollable Markdown spec & architecture detail view, 4 exercises per project, **progressive spoiler-folded Hints (`h` cycles Hint 1 → 2 → 3)**, reference links, and `y` OSC 52 copy of the `./catalogue/project_grader/pgrade init --project <CODE>` command.
- **Articles & Primers Markdown Reader (`d`):** **21 full-text embedded articles** (7 original deep primers covering LeetCode patterns, puzzles/brainteasers/game theory, data structures, CS theory/complexity/distributed systems, algorithms/strings/math/geometry, hardware/memory/concurrency/async, and crypto/compression/FlashAttention/ZK/formal verification, plus primers 47–49 on neuroscience/BCI, law/ethics/privacy and operations research — alongside all 9 `leetcode/docs/` deep dives, `RUST_LANGUAGE_GUIDE.md`, and `sort-bench/OPTIMIZATIONS.md`). Styled Markdown rendering (headings, code blocks with gutter, inline code, tables, blockquotes, lists), full-text `/` search with hit counts and `n`/`N` match jumping, reading progress `%` + scrollbar, and persistent Read/Unread tracking (`m`, saved in `progress.json`).
- **Live Theme Cycling (`T`):** switch between `TrueColor` → `ANSI-256` → `ANSI-16` → `NO_COLOR` on the fly inside any screen.
- **Inline Markdown on Cards:** `` `code` `` spans and `**bold**` emphasis render cleanly inside Question/Answer panels.
- **Rust References Library (`l`):** built-in browsable library parsed from [`../../RUST_REFERENCES.md`](../../RUST_REFERENCES.md) (600 curated entries in 41 categories). Left category list with `▶` active marker, right pane with selected-entry marker + title/description/underlined URL + scrollbar; `←/→`/Tab categories, `↑/↓`/PgUp/PgDn select, `Enter` opens a detail view, `/` searches across all categories (live filter, Backspace, Ctrl+U clear), and `y` in detail copies the URL via OSC 52 (works over SSH). `Esc` clears search/returns/closes; `l` closes the library.
- **Persistent spaced repetition:** every rating updates per-card history/ease/interval/due date in a JSON progress file (default `~/.local/share/quiz_cli/progress.json`, override with `--progress FILE`, disable `--no-progress`). Card header shows `new card` / `due in Nd` / `due now`; revealed view shows review history (`Seen N× · recall% · last rating`); rating cards show the next interval (e.g., `Again +1d`, `Good +3d`). `--due` starts a session with only due cards; `--weakest` orders previously-seen cards by lowest accuracy; progress is saved after every action and survives restarts.
- **Help overlay:** scrim-dimmed modal with grouped keyboard reference (`?`), opaque elevated card, two-column layout on wide terminals.
- **Theme & accessibility:** semantic token themes with TrueColor / ANSI-256 / ANSI-16 / genuinely color-free `NO_COLOR` tiers; `--color auto|always|never|truecolor|256|16` and `--no-color`; respects `NO_COLOR`/`COLORTERM`/`TERM` in auto mode; state is conveyed by glyph + label + weight as well as color (e.g., `✓ ◆ ✗` progress dots, `▶` active team, `★` bookmarks).
- **Calm redraws:** redraws only on input/status/resize or once per elapsed second (no continuous animation).
- **Terminal safety:** `ratatui::try_init()`/`restore()` (raw mode + alternate screen + panic hook); `q`/`Esc` exits cleanly; plain mode auto-selected when not a TTY (`--plain` forces line mode).

### Keybindings

| Key | Action |
|---|---|
| `Enter` / `Space` | Reveal answer; next card in exam mode |
| `1` / `2` / `3` / `4` | Grade recall: Again / Hard / Good / Easy |
| `y` / `n` | Quick aliases: Good / Again |
| `b` | Toggle bookmark on current card |
| `p` | Open 300-Project Master Catalogue (`←/→` tier, `↑/↓` select, `Enter` spec, `h` cycle Hint 1–3, `y` copy `pgrade init`, `/` search, `g/G` top/end) |
| `d` | Open Articles & Primers Reader (`←/→` category, `Enter` read, `m` mark read, `/` full-text search, `n/N` match jump, `g/G` top/end) |
| `l` | Open Rust References Library (`←/→` category, `↑/↓` select, `Enter` detail, `/` search, `y` copy URL in detail, `Esc/l` back) |
| `s` | Return directly to Study workspace |
| `T` | Cycle color theme tier (`TrueColor` / `ANSI-256` / `ANSI-16` / `NO_COLOR`) |
| `↑`/`k`, `↓`/`j` | Scroll content by one line |
| `PgUp` / `PgDn` | Scroll by eight lines |
| `?` | Toggle help overlay (`Esc`/`Enter`/`?` closes) |
| `r` | Summary: review missed + bookmarked cards |
| `a` | Summary: restart full deck |
| `e` | Summary: export Markdown report |
| `q` / `Esc` | Quit |

## Sources

- `questions` (`rust-questions`) — Rust interview Q&A (`interview/QUESTIONS.md`)
- `cards` (`rust-cards`) — algorithm/Rust flashcards (`leetcode/FLASHCARDS.md`)
- `embedded-questions` (`robotics-questions`) — embedded Rust & robotics Q&A (`embedded/QUESTIONS.md`, 40 cards)
- `embedded-cards` (`robotics-cards`) — embedded/robotics flashcards (`embedded/FLASHCARDS.md`, 66 cards)
- `embedded` (`robotics`) — both embedded/robotics banks
- `catalogue-questions` (`projects-questions`) — 300-Project Master Catalogue Q&A (`catalogue/QUESTIONS.md`)
- `catalogue-cards` (`projects-cards`) — 300-Project Master Catalogue flashcards (`catalogue/FLASHCARDS.md`)
- `catalogue` (`projects`) — both catalogue banks
- `all` (default) — every bank combined

## Options

- `--source <name>`, `--view <study|projects|primers|refs>`, `--count <N>`, `--seed <S>` (deterministic xorshift shuffle; time-based if omitted)
- `--exam` — reveal answers without self-grading (reading drill)
- `--pair` — hot-seat two-team study mode (alternating turns, team scores, winner)
- `--deck <FILE>` — load a custom Markdown deck (Q&A `<details>` blocks and/or `| Front | Back |` tables); repeatable; see `example_deck.md`
- `--export <FILE>` — write a Markdown session report (also summary key `e`; defaults to `quiz_report.md`)
- `--progress <FILE>` — spaced-repetition progress JSON (default `~/.local/share/quiz_cli/progress.json` or `$XDG_DATA_HOME/quiz_cli/progress.json`)
- `--no-progress` — do not load/save progress
- `--due` — study only previously-seen cards that are due for review
- `--weakest` — study weakest previously-seen cards first (lowest accuracy)
- `--plain` / `--tui` — force line-based or TUI mode
- `--color <auto|always|never|truecolor|256|16>` / `--no-color` — terminal color capability override
- `-h`, `--help` — full usage/keybinding help

### Example commands

```bash
# Solo 15-card embedded Q&A quiz
cargo run -- --source embedded-questions --count 15 --seed 7

# Pair Study with a shared group deck + exported report
cargo run -- --deck example_deck.md --pair --export group_report.md

# Exam drill over embedded flashcards
cargo run -- --source embedded-cards --exam --count 30

# Plain line mode (CI/piped use)
cargo run -- --source all --count 10 --plain
```

## Custom deck format

A custom deck is any Markdown file containing one or both card formats:

```markdown
<details><summary>Question?</summary>
Answer.
</details>

| Front | Back |
|---|---|
| Question? | Answer. |
```

Cards load with source tag `custom:<file-stem>` (shown in the UI/report). Share the file with teammates, run `--pair`, and export the Markdown report for review.

## Implementation notes

- `src/lib.rs` — Markdown parsers, card banks, deterministic shuffle, `Score`, session builder.
- `src/app.rs` — TUI-independent state machine (`QuizApp`, `Phase`, `Action`): reveal/grade/advance/restart/scroll/help/quit, with unit tests.
- `src/tui.rs` — responsive widgets/layout (`draw`/`draw_with_theme`), tested with `TestBackend` for question, revealed, exam, pair, summary, help/scrim, NO_COLOR, long-content scrollbar, narrow, and tiny terminals.
- `src/theme.rs` — semantic `Theme` tokens + `ColorMode` resolution (`NO_COLOR`, `COLORTERM`, `TERM`, CLI override) with unit tests.
- `src/references.rs` — parser for `RUST_REFERENCES.md` (categories/entries/descriptions) embedded at compile time via `include_str!`; base64 encoder for OSC 52; unit tests for malformed input/real-file coverage.
- `src/progress.rs` — JSON `ProgressStore`/`CardProgress`, stable FNV-1a card keys, SM-2-lite scheduler (`Again/Hard/Good/Easy`), due/weakest filters, atomic save/load, unit tests.
- **References content:** [`../../RUST_REFERENCES.md`](../../RUST_REFERENCES.md) (update that Markdown file; the TUI picks it up on rebuild).
- `src/main.rs` — CLI parsing, crossterm event loop/key mapping, TUI init/restore, plain fallback.
- **Tests:** 69 tests (parsers, sources, custom decks, shuffle, score, progress scheduler/store/roundtrip, app state machine incl. ratings/pair/bookmarks/review/export/references search/detail/copy/progress, Markdown report, base64, semantic themes/resolution, TUI rendering incl. references library/search/detail/progress/NO_COLOR/tiny); run `cargo test`.
- **Extend it:** timed mock mode (`--minutes 45`) with countdown, export missed cards to Anki CSV, persist weighted confidence/miss counts, launch problem sets from `MOCK_SETS.md`, or add a charts view for score history.
