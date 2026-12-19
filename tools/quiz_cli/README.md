# quiz_cli — interview quiz / flashcard / mock drill runner

A std-only CLI that parses the repository's Rust Q&A bank (`interview/QUESTIONS.md`) and flashcard deck (`leetcode/FLASHCARDS.md`) from Markdown and runs interactive recall sessions.

## Run

```bash
cd tools/quiz_cli
cargo test

# Interactive quiz over everything, shuffled, 20 cards
cargo run -- --source all --count 20 --seed 7

# Only Rust language Q&A
cargo run -- --source questions --count 15

# Only algorithm/Rust flashcards, reading drill (no self-grading)
cargo run -- --source cards --exam --count 30
```

Controls: press **Enter** to reveal the answer, then **y**/**n** to self-grade (or **q** to quit). At the end you get a percentage and a list of missed prompts to review.

## Implementation notes

- **No dependencies:** hand-written Markdown parsers for `<details><summary>` Q&A blocks and `| front | back |` table rows.
- **Deterministic shuffling** with xorshift PRNG (`--seed`); time-based seed if omitted.
- **Cards are embedded at compile time** via `include_str!`, so the binary works from anywhere; `load_from_dir` lets library users reload from a repo checkout.
- **Tests:** parser counts, deterministic shuffle, session building/filtering, score/missed tracking.
- **Extend it:** add a timed mock mode (`--minutes 45`) with periodic alarms, parse `MOCK_SETS.md` to launch a problem set checklist, export missed cards to Anki CSV, or add weighted sampling by confidence/miss count persisted in a local file.

## Sources

- `questions` / `cards` — Rust interview Q&A and algorithm flashcards
- `embedded-questions` / `embedded-cards` — embedded Rust & robotics banks from `embedded/QUESTIONS.md` and `embedded/FLASHCARDS.md`
- `embedded` — both embedded/robotics banks
- `all` (default) — every bank

```bash
cargo run -- --source embedded-questions --count 15 --seed 7
cargo run -- --source embedded-cards --exam --count 30
```
