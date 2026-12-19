# `quiz_cli` TUI Design Plan & Review

This document records the web research, design synthesis, plan review, implementation mapping, and post-implementation review for the ratatui study workspace in `tools/quiz_cli`.

---

## 1. Research: what makes the best ratatui TUIs feel polished?

Sources reviewed (2026):

- [Ratatui Showcase — Apps](https://ratatui.rs/showcase/apps/) — gallery including atuin, television, yazi, gitui, bottom, slumber, trippy, csvlens, openapi-tui.
- [Television UI tips & forum critique](https://alexpasmantier.github.io/television/advanced/tips-and-tricks/) — minimal UI default, opt-in borders/preview, **which-key/help panel**, status bar, multi-preview dot indicators (`⟨ ● ○ ⟩`), reduced boxes (ratatui forum feedback: high contrast, clearer hierarchy/focus, fewer boxes/lines; non-focused panes low-contrast).
- [tuile dashboard recipe](https://osyna.github.io/tuile/recipes/dashboard) — strict 1-line header/body/footer rhythm, 1-cell gaps, stateless stat cards, semantic variants (`Success`/`Error`), single focused panel, honest animation/redraw gating, semantic theme tokens.
- [tui-kiso docs](https://docs.rs/tui-kiso/latest/tui_kiso/) — typography-first design: no border cages; title + rule sections; cards via fill/padding; **scrim + opaque modal**; badges with tone-tinted text; redundant state cues (glyph + weight + color); explicit truncation/wrap; focus bars.
- [Ratatui layout recipe](https://ratatui.rs/recipes/layout/) and [terminal color recipe](https://ratatui.rs/recipes/apps/color-palettes/) — constraint-based layout; semantic `Theme` tokens with TrueColor / ANSI-256 / ANSI-16 / `NO_COLOR` tiers, CLI override, respect `NO_COLOR` unconditionally.
- [TUI best practices](https://sempervent.github.io/best-practices/rust/tui-applications/) and [tui-kit keybind bar](https://docs.rs/tui-kit/latest/tui_kit/) — consistent keyboard model, contextual footer with 3–5 top keys, `?` full help overlay, modals drawn last with `Clear`, good contrast.
- [The Terminal Renaissance](https://hyperbliss.tech/blog/terminal-renaissance/) — semantic color slots (`text`, `muted`, `accent`, `success`, `warning`, `error`, `info`), progressive disclosure, 16-color baseline + truecolor enhancement, readability without color.
- [Todo TUI UX polish](https://blog.rafaelfernandez.dev/posts/todo-tui-rust-4-ux-polish-input-popup/) — color encodes meaning (not decoration); modal popup with `Clear`, title color by mode, help hint.

### Distilled principles for our study workspace

1. **Calm, typographic hierarchy, fewer boxes.** Structure with rules, spacing, weight, and a single focused pane border — not nested boxes around every section. Sidebar/footer/chrome stay low-contrast; the card workspace is the visual focus.
2. **Color encodes meaning; shape/glyph/weight carry it too.** Semantic tokens only (`brand`, `accent`, `text`, `muted`, `border`, `border_focus`, `success`, `warning`, `danger`, `info`, `bookmark`, `team_a/b`, `answer`, `key`, `overlay`). Every color cue has a redundant glyph/label (`▶` active team, `★` bookmark, `[1] Again`, `✓/●/○` progress dots).
3. **Terminal capability tiers + `NO_COLOR`.** TrueColor palette by default when supported; ANSI-256 and ANSI-16 (named terminal palette) fallbacks; a genuinely color-free `NO_COLOR` theme using `BOLD`/`DIM`/`REVERSED`/`UNDERLINED`; `--color=auto|always|never|truecolor|256|16` override.
4. **One focus ring, one interactive pane.** The card workspace has the focused border/accent; sidebar sections use thin rules and muted headings; overlays dim the background with a **scrim** and render an opaque elevated modal (`Clear`).
5. **Progressive disclosure + contextual keybar.** Footer shows only the 4–6 keys relevant to the current phase/mode; `?` opens the full grouped shortcut guide; `--help` documents everything.
6. **Dashboard-like summary with stat cards.** Score, streak, review queue, bookmarks, time, team results, rating bars, accuracy by source, and missed/bookmarked lists with clear labels/values.
7. **Calm motion & honest redraws.** No decorative animation; redraw only on input, status/export changes, resize, or when the elapsed-second display actually changes (not 10 fps).
8. **Educational & collaborative affordances visible in UI.** Retrieval-first prompts before reveal, "explain aloud, then grade" recall check, 4-level Again/Hard/Good/Easy grading feeding a review queue, pair/team scoreboard and turn handoff, custom community decks, shareable Markdown session report.
9. **Overflow discipline.** Wrapped content with a visible scrollbar when needed, explicit truncation/wrap, safe fallbacks for narrow/tiny terminals, no panics.

---

## 2. Design plan (v1)

### A. New `theme.rs` (semantic theme + color modes)
- `Theme` struct with semantic styles: `brand`, `accent`, `text`, `muted`, `dim`, `border`, `border_focus`, `answer`, `success`, `warning`, `danger`, `info`, `bookmark`, `team_a`, `team_b`, `key_style`, `title_style`, `overlay_bg` (optional surface), `selected_style`.
- Constructors:
  - `Theme::true_color()` — high-contrast modern palette (catppuccin/tokyo-night-inspired, saturated enough to pop: cyan/teal brand, green success, amber warning, coral danger, lavender accent, sky answer, rose/mint teams).
  - `Theme::ansi_256()` — indexed equivalents.
  - `Theme::ansi_16()` — named ANSI baseline following user's terminal theme.
  - `Theme::no_color()` — `Color::Reset` only; emphasis via BOLD/DIM/REVERSED/UNDERLINED; active team selection uses REVERSED prefix/arrow.
- `ColorMode` (`Auto`, `Always`, `Never`, `TrueColor`, `Ansi256`, `Ansi16`) with `parse`, `resolve_with(mode, env_lookup)` reading `NO_COLOR`, `COLORTERM`, `TERM`, `CLICOLOR`/`CLICOLOR_FORCE` in priority order; CLI overrides env except `NO_COLOR` when mode is Auto/Never? Decision: explicit CLI mode wins; otherwise `NO_COLOR` → color-free; else `COLORTERM` truecolor → TrueColor; `TERM` contains `256color` → Ansi256; else Ansi16. `--color=always` forces TrueColor even if NO_COLOR? Research precedence CLI → config → NO_COLOR → detected; so explicit CLI wins. `--color=never` = NO_COLOR theme. `--no-color` alias for `--color=never`.
- Tests: no Rgb/Indexed in ANSI16/NO_COLOR; NO_COLOR env selects no_color in Auto; COLORTERM selects truecolor; CLI override; `parse` accepts aliases (`auto`, `always`, `never`, `truecolor`, `256`, `16`, `no-color`).

### B. `tui.rs` restyle (responsive, fewer boxes)
- **Wide (≥ 96 cols, ≥ 20 rows):**
  - Left sidebar width 30, separated by a single right vertical rule (`Borders::RIGHT`, `theme.border`) — no boxed sidebar panels.
  - Main area: app bar (2 rows: brand/source/badges/card position + thin rule), focused card workspace (`Block::bordered` rounded, `border_focus`), footer (2 rows: contextual keybar + status/tip, thin top rule, no box).
  - Sidebar sections with uppercase muted labels + thin rules: DECK (source wrapped, mode/reset badges), PROGRESS (custom `█░` bar, card x/y, progress dots for ≤12 cards), SCORE/TEAMS (solo score/accuracy/streak or pair team cards with `▶` active team highlighted), SESSION (time, bookmarks, review queue), status toast if set, STUDY TIP with left accent marker (`▌`).
  - Body content:
    - Question: compact meta row + `▌ QUESTION` accented label + high-contrast wrapped question + retrieval prompt + key hints.
    - Revealed: dimmed question recap + rule; `▌ ANSWER` + answer; rule; recall-check section; **four rating cards** (grid: 1×4 if inner width ≥ 64, 2×2 if ≥ 34, stacked otherwise) with key badge, label, short description, colored tone + glyph.
    - Summary: 4 **stat cards** row (Score / Best streak / Review queue / Bookmarks or Time) adapted to width; pair team results; rating breakdown bars; accuracy by source; missed/bookmarked lists with glyphs; action keybar.
- **Narrow (< 96 cols / < 20 rows):** no sidebar; compact header, progress bar, card workspace, footer; same content adapts (rating cards wrap).
- **Tiny (< 44 cols or < 10 rows):** safe minimal text view without panics.
- **Header:** brand mark `◆`, source breadcrumb, mode badge (`QUIZ`/`EXAM`/`PAIR STUDY`), phase badge, card position, active team/bookmark indicator; right-aligned compact score/time where width allows.
- **Footer:** key chips + muted actions separated by `·`; second line = status toast (`●`) or study tip/team handoff.
- **Scrim modal help:** before drawing modal, dim background cells via `frame.buffer_mut()` (`Modifier::DIM`); popup uses `Clear`, focused border + themed surface background (when theme has one), two-column layout when width ≥ 72 else single column; sections: Study flow & grading, Navigation & tools, Pair & collaboration, Export/decks; footer hint.
- **Scrollbar:** render vertical scrollbar inside body content area when `max_scroll > 0` using ratatui `Scrollbar` with themed thumb/track; hidden when content fits.

### C. App state additions
- Make `max_scroll()` public (`pub fn max_scroll(&self) -> u16`).
- Add helper `card_states`? Renderer can compute progress dots from index/phase/ratings: completed = index (or cards.len on Summary); dot states: current `◉`, graded correct `●`, graded again/hard `◆`? Keep: `✓` correct, `!` needs review, `◉` current, `○` upcoming. Renderer derives from `ratings()`, `index()`, `phase()`.
- Keep existing tests green.

### D. `main.rs`
- Add `--color <auto|always|never|truecolor|256|16>` and `--no-color`; resolve `Theme`; call `tui::draw_with_theme(frame, &app, &theme)`.
- Event loop: dirty-redraw gating (draw on input/export/resize or elapsed-second change); poll 100 ms; handle `Event::Resize`; timer updates still each loop.
- Keep plain mode unchanged (maybe honor --color no effect).

### E. Tests & docs
- Theme unit tests; TUI render tests for wide/narrow/tiny, question/revealed/pair/summary/help/scrim/NO_COLOR/scrollbar; update existing assertions for new labels; `DESIGN.md` and README updates.

---

## 3. Plan review (before coding)

Reviewed the plan against the research and project constraints; adjustments:

1. **Full-screen backgrounds are risky** across light/dark user terminals and `NO_COLOR`. **Change:** do not paint full-screen bg; only use `overlay_bg` on the modal (truecolor/256 only) and badges/selection; keep base terminal background. ANSI-16/NO_COLOR rely on terminal theme + modifiers.
2. **Too many borders was the #1 critique in research.** **Change:** drop boxed sidebar panels and boxed footer/header; sidebar uses a single right divider + section rules; main workspace keeps the only focus border; summary uses stat cards without borders (or subtle fill when truecolor overlay? no) so there is still one focus ring.
3. **Scrim implementation:** `Frame::buffer_mut()` is available in ratatui 0.30; apply `Modifier::DIM` to cells in the frame before Draw. **Risk:** DIM may be subtle in some terminals; also keep modal border bright + opaque background (truecolor/256) and an explicit `Clear`; test buffer content and that modal covers background.
4. **Scrollbar on bordered block:** ratatui Scrollbar draws at the right edge of its area, which would overwrite the right border. **Decision:** render scrollbar on the **inner** body rect (area inset by 1 cell) so it sits inside padding, or adjust area to `inner_area` right column; verify with TestBackend.
5. **Rating cards width math:** 4 cards each need ~16–18 cols; require inner width ≥ 68 for 1×4, ≥ 36 for 2×2, else stacked; avoid overflow/truncating descriptions — in 1×4 show concise labels + descriptions; in narrower layouts show label + description on one line each.
6. **Help content fits small terminals:** two-column layout only when popup inner width ≥ 66; single-column otherwise; trim lower-priority lines if height < 16; ensure no panic on 24×8.
7. **Timer redraw gating:** setting `elapsed_secs` only changes display every second; loop must still wake on key events (poll 100ms) and redraw on resize. Implement `dirty` flag + `last_sec`; initial draw always. Keep export status update setting dirty (handled in same iteration because we draw next loop; ensure after applying action we `continue` to draw immediately rather than waiting for poll? Current loop draws at top then polls; after key action, next iteration draws immediately — yes).
8. **NO_COLOR + crossterm:** explicit `--color=never` uses Reset + modifiers; for `Auto` honor `NO_COLOR`. Provide `--color=always` override as documented. Tests check styles directly.
9. **Header right-alignment:** avoid a tiny horizontal split that truncates brand on 44–60 col terminals; use single-line compact spans when width < 80, two-part split when ≥ 80.
10. **Terminal compatibility:** stick to Unicode glyphs widely supported (`◆`, `▌`, `▸`, `▾`, `▶`, `★`, `●`, `◉`, `○`, `✓`, `█`, `░`, `─`, `·`); avoid Nerd Font/emoji; all tests via TestBackend and PTY.
11. **Performance:** stateless rendering like tuile; no per-frame allocations beyond normal Vec lines (fine at 10Hz max, and now ~1Hz idle redraw).
12. **Collaboration/education:** the existing Pair Study, custom decks, review queue, export stay; polish labels/copy so users understand grading semantics ("Again/Hard join review queue") and handoff in pair mode.

---

## 4. Implementation mapping

| Research principle | Implementation |
|---|---|
| Semantic tokens + capability tiers | `src/theme.rs`: `Theme`, `ColorMode`, `resolve_with(env)`; `--color`/`--no-color` in `main.rs` |
| Fewer borders, typographic sections | `src/tui.rs`: borderless sidebar sections with title + rule, single focused workspace border, borderless header/footer with rules |
| Focus + scrim modal | `apply_scrim(frame, area)` mutates buffer styles with `Modifier::DIM`; opaque `Clear` + themed surface modal with two-column help |
| Stat cards / dashboard summary | `stat_card_row()` helper for summary metrics; pair team cards; rating breakdown bars; source accuracy |
| Rating cards | `draw_rating_cards()` responsive 1×4 / 2×2 / stacked `[1] Again …` cards with descriptions and semantic colors |
| Progressive disclosure | contextual footer keybar (≤ 6 keys) + grouped help overlay + `--help` |
| Calm motion / redraw gating | `main.rs` dirty flag + per-second timer update + resize handling |
| Overflow discipline | wrapped text, scrollbar (`ratatui::widgets::Scrollbar`) inside body, tiny-terminal fallback |
| Redundant state cues | glyph + label + color for teams, bookmarks, ratings, progress dots, missed list, modal titles |
| Educational/collaborative UX | retrieval-first prompt, "explain aloud then grade" checklist, review queue, Pair Study handoff/turn badge, custom decks, export |
| Reference library entry | `l` opens scrim modal with category sidebar + annotated links (`RUST_REFERENCES.md` → `src/references.rs`), reachable from footer/sidebar/help |

---

## 5. Post-implementation review & fixes

Implementation was reviewed with `TestBackend` frame dumps (wide 120×34, narrow 78×24, summary 120×36, help modal, NO_COLOR), clippy/tests, and a real PTY run. Findings and fixes applied:

1. **Progress percentage mismatch (fixed):** the gauge used completed fraction (`index/len`) while the label said `Card 1/3`, showing `0%` on the first card and feeling stale. Added `QuizApp::position_ratio()` (`(index+1)/len` for active cards, `1.0` at summary) and switched gauges/labels to it (`Card 1/3 · 33%`). `progress_ratio()` kept for completion semantics/tests.
2. **Sidebar progress line truncation (fixed):** bar row appended a truncated source label (`embedde…`) duplicating the DECK section. Removed the duplicate; bar now spans cleanly up to 24 cells.
3. **Rating card title spacing (fixed):** title rendered `1  Again` with awkward extra spaces; switched to the shared `key_chip("[1]")` + label style and cleaner border titles (`[1] Again`).
4. **Footer keybar overflow (fixed):** 6-key bar clipped at 78 cols and the tip line clipped mid-word. Applied progressive disclosure (4–5 contextual keys in footer; full list in `?` modal) and `fit()` ellipsis for the status/tip/handoff line.
5. **App bar clipping (fixed during implementation review):** original header clipped source/badges in pair mode at 120 cols. Added budget-aware app bar (drops/shortens brand/source first, keeps mode/phase/team/bookmark badges, right-aligns card position only when width allows) and tested pair mode.
6. **Redundant glyph cues strengthened (fixed):** progress dots and missed list now distinguish states by glyph as well as color: `✓` correct, `◆` Hard, `✗` Again, `◉` current, `○` upcoming, `●` ungraded; active team uses `▶` + bold/underline; bookmark uses `★`.
7. **Scrim/modal verified:** `TestBackend` confirms background cells receive `Modifier::DIM`, the modal covers with `Clear`, and colorized themes use an opaque overlay surface; NO_COLOR theme leaks zero RGB/Indexed colors and encodes emphasis via REVERSED/BOLD/UNDERLINE.
8. **Narrow/tiny layouts verified:** 70×24 (no sidebar), 60×16 (inline rating guide), 44×10, and 20×8 (tiny fallback) render without panics; rating strip degrades to inline instructions below 58 cols / 12 rows.
9. **Calm redraws (implemented):** TUI loop redraws only when dirty (key/action/export/resize) or when the elapsed-second display changes; poll remains 100 ms so key input stays responsive.
10. **Remaining known trade-offs:** TrueColor palette is tuned for dark terminal backgrounds (primary text uses `Color::Reset`); light-theme users can choose `--color=16` or `--color=never`. Help modal is not scrollable on very short terminals (content clips gracefully; no panic). Scrollbar uses approximate scroll range derived from content length.

All tests, clippy `-D warnings`, a PTY interaction run (reveal, grade, summary, quit), and the full repo validation pass after fixes.

### Follow-up: References Library search/detail + spaced repetition

- Library gained selection-based navigation, cross-category search (`/`, Backspace, Ctrl+U, Enter apply, Esc clear), an entry detail view with full description/URL, and OSC 52 clipboard copy (`y`) with status toast.
- Added `src/progress.rs` JSON progress + SM-2-lite scheduler (`Again 1d`, `Hard 2d`, `Good 3d`, `Easy 7d` for new cards; ease-adjusted afterward), stable FNV-1a card keys, atomic save, `--progress`/`--no-progress`/`--due`/`--weakest`; UI shows due labels, review history, and next-review intervals per rating.

### Follow-up: References Library screen

Added a curated [`RUST_REFERENCES.md`](../../RUST_REFERENCES.md) (189 annotated links across 10 categories including this repository's own docs) and a Library entry in the TUI: sidebar Session quick entry (`l References · ? Help`), contextual footer `l Library`, help overlay row, Library key. The screen uses a scrim + opaque modal with a selectable category list on the left and title/description/underline-URL entries on the right, scrollbar for long categories, and `←/→`/Tab + `↑/↓`/PgUp/PgDn + `Esc/l` navigation. Covered by parser tests and TestBackend render/scroll/NO_COLOR/tiny tests (45 total).
