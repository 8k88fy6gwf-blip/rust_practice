# Contributing

Contributions to `rust_practice` are welcome: issue reports, fixes, new exercises, drivers, docs, and simulator features. This is a learning and portfolio workspace, so examples should stay educational and reproducible.

## Ground rules

- Be respectful. Keep examples educational and safe — especially motor, power, and battery code; document hazards and safe states.
- Do not commit secrets, calibration keys, credentials, or untrusted binaries.
- New code should be `no_std` where it targets MCUs, avoid unnecessary dependencies and `unsafe`, and include tests.
- By contributing you agree your changes are licensed under the repo [`LICENSE`](LICENSE) (MIT).

## Local checks before opening a PR

Run the same checks as CI:

```bash
python3 scripts/check_docs.py
./grader/grade selfcheck

# Host crates: fmt, clippy -D warnings, tests
for d in . leetcode leetcode/easy_medium interview projects/task-cli projects/tokio-service projects/web-api tools/quiz_cli grader embedded/sim embedded/drivers embedded/firmware-template embedded/ros2-bridge; do
  (cd "$d" && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test) || exit 1
done

# Embedded no_std + flashable board checks
rustup target add thumbv7em-none-eabihf
cargo check --manifest-path embedded/sim/Cargo.toml --no-default-features --features libm --target thumbv7em-none-eabihf
cargo check --manifest-path embedded/drivers/Cargo.toml --target thumbv7em-none-eabihf
cargo check --manifest-path embedded/firmware-template/Cargo.toml --target thumbv7em-none-eabihf
cargo fmt --manifest-path embedded/board-firmware/Cargo.toml --check
cargo clippy --manifest-path embedded/board-firmware/Cargo.toml --target thumbv7em-none-eabihf -- -D warnings
cargo build --release --manifest-path embedded/board-firmware/Cargo.toml --target thumbv7em-none-eabihf
```

Install `rustfmt`, `clippy`, and the `thumbv7em-none-eabihf` target via `rustup`.

## Where to contribute

| Area | Files | Notes |
|---|---|---|
| Rust/embedded/robotics docs | `RUST_REFERENCES.md`, `embedded/*.md`, `interview/*.md`, `ROADMAP.md`, `README.md` | Keep links valid (`scripts/check_docs.py` validates relative markdown links); update the section README tables when adding pages |
| Simulator/control math | `embedded/sim/src/*.rs` | Keep `no_std` core modules (`math`, `pid`, `kinematics`, `odometry`, `filters`, `transform`, `profile`, `pure_pursuit`, `arm`, `ekf`, `noise`) free of `std`/alloc; document units/frames/sign conventions; add deterministic tests |
| Sensor drivers | `embedded/drivers/src/*.rs` | `#![no_std]`, generic over `embedded-hal` traits, fixed buffers, typed errors, mock-bus tests, datasheet references |
| Firmware core | `embedded/firmware-template/src/*.rs` | `no_std`, bounded/no allocation in ISR/control paths, safety timeouts/latches, tests for protocol/framing/error paths; update protocol docs and `ros2-bridge` if messages change |
| Host bridge/ROS 2/Zenoh | `embedded/ros2-bridge/` | Keep fake-hardware tests fast/deterministic; document ROS 2 topic/QoS/TF mapping; new transports (serial/CAN/Zenoh) should preserve framing/lease/safety invariants |
| Quiz TUI | `tools/quiz_cli/` | App state in `src/app.rs` (tested), widgets in `src/tui.rs` (TestBackend render tests), terminal/input loop in `src/main.rs`; update `--help` and README keybindings |
| Algorithms/grader | `leetcode/`, `grader/`, `submissions/README.md` | If adding problems regenerate fixtures (`grader/tools/gen_rs` + `grader/tools/build_manifest.py`); run `./grader/grade selfcheck` |
| Notes/projects | `embedded/06_projects_and_exercises.md`, project READMEs | Include hardware/BOM, pin map, safety analysis, measurements, and what failed/why |

## Adding an embedded Q&A / flashcard

- Q&A cards: `embedded/QUESTIONS.md` — `<details><summary>Question</summary>` followed by answer and `</details>`.
- Flashcards: `embedded/FLASHCARDS.md` — Markdown table `| Front | Back |` (avoid `|` inside cells).
- Both are compiled into `tools/quiz_cli` via `include_str!`; run `cd tools/quiz_cli && cargo test`.

## Writing style

These expectations apply to new primers, study cards, lab docs, README updates, and UI copy.

- Voice: calm, direct, and concrete. Prefer plain statements and specific nouns and verbs; avoid hype, exclamation marks, and filler such as "powerful", "seamless", or "everything you need".
- Terminology: use the project's names consistently — Web Studio, primers, study decks, Field Ledger, Today's Sitting, projects, labs, references. Use "study decks" for the spaced-repetition decks and "cards" for their entries.
- Counts and links: state each fact or count once, where the reader needs it, and keep it aligned with the source data. Run `python3 scripts/check_docs.py` after changing docs or links.
- Primers: open with what the reader will learn and any prerequisites; keep one main idea per section; use runnable `std`-only examples with expected output; define terms on first use; link to related projects, labs, and references.
- Study cards: one fact or decision per card. The front asks a single question; the back gives the answer and a short reason. Avoid trivia, multi-part questions, and ambiguous wording; keep code snippets minimal and cite a reference when useful.
- Lab docs: state the goal, prerequisites, and commands in order; show expected output and how to verify it; explain what to try when a check fails. Note any network requirement and keep offline claims accurate.
- UI copy: use sentence case for labels and short imperative verbs for actions ("Run tests", "Copy link"). Dialogs should say what will happen and whether it can be undone; toasts should report the outcome in one line. Use the feature names above and avoid marketing language or exclamation marks.

## Commit / PR style

- Focused commits with clear messages (what and why); keep formatting, lint, and CI green.
- Mention hardware tested (board/revision/scope/logic analyzer) or explicitly note "host-only verified".
- Report measurements and known limitations honestly; attach logs or diagrams for robotics and firmware changes where useful.
