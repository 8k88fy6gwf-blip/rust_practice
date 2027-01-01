# rust_practice

[![CI](https://github.com/8k88fy6gwf-blip/rust_practice/actions/workflows/ci.yml/badge.svg)](https://github.com/8k88fy6gwf-blip/rust_practice/actions/workflows/ci.yml)

Rust practice repository: algorithms, Rust interview preparation, systems/performance projects, and an optimization course.

**Live Web Studio:** [https://8k88fy6gwf-blip.github.io/rust_practice/](https://8k88fy6gwf-blip.github.io/rust_practice/) — the 300-project catalogue, 60 primers/deep dives, 1330 study cards across 40 decks, 60 hands-on labs, 16 learning paths, and a 600-entry reference library compiled into a Rust WebAssembly core, with three study atmospheres, a Today's Sitting ritual timer, a Field Ledger of completion seals, a browser code editor, local drafts, a live hidden-test runner, and a downloadable offline bundle.

## Contents

- **`src/`** — small Rust exercises, including a generic quicksort implementation.
- **`ROADMAP.md`** — recommended end-to-end Rust proficiency roadmap (phases, weekly rhythm, specialization tracks, mastery rubric).
- **`RUST_REFERENCES.md`** — curated master list of useful Rust and systems references (600 annotated entries across 41 categories, including official docs/books, language depth, async/concurrency, embedded/robotics, algorithms, performance/systems/unsafe, testing/safety/tooling, crates/ecosystem, compilers/VMs, OS/kernel, distributed/databases, networking/web, GPU/graphics/WASM, AI/ML/LLM, security/crypto/verification, math/CS theory, finance, physics, bioinformatics, cloud/DevOps, data engineering, hardware/EDA, aerospace/control, energy/geospatial, health informatics, education/HCI, architecture/performance, post-quantum crypto, formal methods, chemistry/materials, economics/game theory, linguistics/NLP/knowledge graphs, and new neuroscience/BCI, law/ethics/privacy policy, philosophy/logic/decision theory, operations research/supply chain, and art/design/interaction sections). Browse it inside the quiz TUI Library screen with `l`, or in the Web Studio Reference Library with bookmarks and search.
- **`leetcode/`** — 100 LeetCode Hard problems solved in std-only Rust (267 tests), plus an `easy_medium/` crate with 192 runnable Easy/Medium solutions/tests, and:
  - `HINTS.md` — hints, patterns, reuse notes, Rust twists, C/Python contrasts for all 100
  - `docs/` — deep dives on DP, graphs, monotonic/search structures, data-structure design, strings/tries/automata, bitmask/digit math, geometry/sweep, backtracking/greedy/games, Rust patterns
  - `EASY_MEDIUM_LADDER.md`, `PROGRESS_TRACKER.md`, `MOCK_SETS.md` — topic ladder, spaced-repetition tracker, timed mock sets
  - `FLASHCARDS.md`, `SCORECARDS.md`, `POSTMORTEM.md` — active recall deck, mock rubrics, mistake log templates
  - `walkthroughs/` — full solution walkthroughs for 30 core problems
  - `CROSS_LANGUAGE.md` — side-by-side C/Python/Rust implementations for 10 problems
- **`interview/`** — Rust interview course: `RUST_LANGUAGE_GUIDE.md`, 65-question `QUESTIONS.md`, `EXERCISES.md`, and runnable examples/tests (`src/`, 27 tests).
- **`projects/`** — portfolio projects: `task-cli` (std-only CLI + library), `tokio-service` (async Tokio key-value HTTP service), and `web-api` (Axum + Serde JSON task API), all with tests.
- **`catalogue/`** — full **300-Project Must-Do Rust Projects Master Catalogue** across 9 tiers (Tier 0 fluency ramp, Tiers 1–5 systems to grandmaster, Tier God frontier, LeetCode Tier LC-01–LC-20, and Algorithms Hall of Fame ALG-01–ALG-140):
  - `tiers/` — 9 deep-dive guides with specs, concepts, architectures, exercises, progressive hints, and references for all 300 projects
  - `HINTS.md`, `EXERCISES.md`, `REFERENCES.md`, `PROGRESS_TRACKER.md`, `QUESTIONS.md`, `FLASHCARDS.md`, `projects-data.json`
  - `project_grader/` (`./catalogue/project_grader/pgrade`) + 300 starter templates (`templates/`), 300 hidden test suites (`tests/`), and 300 verified pure-`std` reference solutions (`solutions/`)
- **`tools/quiz_cli/`** — std-only interactive quiz/flashcard/mock drill runner over the Q&A and flashcard banks.
- **`web/`** — Rust WebAssembly web studio (`web/wasm/` compiles the catalogue, primers, study banks, references, and test-harness builder into a single `.wasm` module; `web/site/` is the CodeMirror editor + reader UI; `./web/build.sh` builds `web/dist/`, `./web/deploy.sh` publishes it to GitHub Pages).
- **`grader/` + `submissions/`** — local grader for all 292 problems: write solutions in `submissions/`, run `./grader/grade grade` for hidden-test correctness, time-budget/complexity targets, and improvement hints.
- **`embedded/`** — large **Embedded Rust & Robotics** section:
  - 7 deep-dive guides + hub: embedded Rust fundamentals, HAL/ownership/async/RTIC/DMA/real-time/safety, hardware/buses/drivers, robotics math/kinematics/control/estimation/SLAM/planning/ROS 2, Rust robotics ecosystem & architectures, 12-week project ladder, 60 interview Q&A + debugging playbooks
  - `sim/` — simulation/algorithm crate (86 tests, `no_std` + `libm` core): PID, kinematics/odometry, filters, quaternions, profiles, pure pursuit, arm FK/IK, noise models, EKF, particle filter, A*/RRT*, closed-loop rover
  - 8 documents (including `08_advanced_topics.md`: FOC/BLDC, visual SLAM/perception/embedded ML, drones/MAVLink, RTOS/multi-core, advanced control/verification, hardware bring-up notebooks)
  - `sim/` — 86-test simulation/algorithm crate (`no_std` + `libm` core), now with arm IK, noise models, EKF, particle filter, A*/RRT* planning
  - `drivers/` — generic `no_std` `embedded-hal` 1.0 drivers: AS5600 (I2C), MPU6050 (I2C), ICM-42688-P (SPI), mock-bus tests (17 tests)
  - `firmware-template/` — `no_std` COBS+CRC protocol, safety state machine, PWM `MotorPair`, and `WheelController` tying `embedded_sim` no_std PID/kinematics into firmware (21 tests)
  - `board-firmware/` — flashable bare-metal STM32F411 template (`cortex-m-rt`, raw MMIO PC13 blinky, `memory.x`, builds a real ELF)
  - `ros2-bridge/` — ROS 2/micro-ROS/Zenoh host bridge with in-memory fake firmware + real localhost UDP transport (`UdpLink`), fake-hardware integration tests (14 tests)
  - `QUESTIONS.md` + `FLASHCARDS.md` — embedded/robotics banks in `tools/quiz_cli` (`--source embedded-questions|embedded-cards|embedded`); `tools/quiz_cli` is now a polished **ratatui study workspace** (typographic sidebar + focus-ring workspace, 4-level Again/Hard/Good/Easy recall grading with persistent spaced repetition (`--progress`, `--due`, `--weakest`, next-review intervals), review queue, bookmarks, streak/timer, Pair Study team mode, custom `--deck` community decks, Markdown report export, searchable References Library with detail view + OSC 52 URL copy, scrim help modal, TrueColor/256/16/NO_COLOR semantic themes with `--color`, calm redraws, 69 tests, `--plain` fallback; design notes in `tools/quiz_cli/DESIGN.md`)
- **`labs/`** — crash-course and applied lab ladders: `llm-ai-crash/` (search → perceptron → backprop → n-gram LM → attention → tiny GPT → LoRA → DPO/GRPO → scaling/diffusion, 35 tests), `networking-crash/` (encodings → checksums → IPv4/UDP/TCP → routing → ARQ → Reno/RTO → HTTP/2 HPACK → DNS → QUIC/BBR, 36 tests), and offline pure-`std` crates for systems emulation, distributed systems, databases, ML/finance, simulation, chemistry, PQC, NLP and economics; together with the companion 9-stage primitives in `ml-labs/` the studio exposes 60 labs across 18 crates and 13 tracks.
- **`sort-bench/`** — a parallel sorting benchmark (bubble sort vs merge sort) in C and Rust, with the optimization course (`JOURNEY.md`, `OPTIMIZATIONS.md`, `RUST_TECHNIQUES.md`, `C_TECHNIQUES.md`, `README.md`).
- **Automation & quality** — GitHub Actions CI (host tests, embedded target checks, ARM64 sort-bench, optional ROS 2/serial features, cargo-deny, cargo-audit, llvm-cov summary), Dependabot, `deny.toml`, PR/issue templates.
- **`LICENSE` / `CONTRIBUTING.md`** — MIT license (Copyright 2026 rust_practice contributors) + contribution/check guide (see `RUST_REFERENCES.md` for the curated learning/reference map).
- **`scripts/check_docs.py`** — documentation/link consistency validator.
- **`.github/workflows/ci.yml`** — CI running docs checks, fmt, clippy, and tests for every crate (including easy_medium, web-api, quiz_cli, embedded/sim).

## Quick start

```bash
# LeetCode crate
cd leetcode && cargo test

# Easy/Medium ladder solutions
cd leetcode/easy_medium && cargo test

# Rust interview examples + quiz runner
cd interview && cargo test
cd tools/quiz_cli && cargo test

# Projects
cd projects/task-cli && cargo test
cd projects/tokio-service && cargo test
cd projects/web-api && cargo test

# Embedded Rust & robotics
cd embedded/sim && cargo test && cargo doc --open
cd embedded/drivers && cargo test
cd embedded/firmware-template && cargo test
cd embedded/ros2-bridge && cargo test && cargo run -- --udp
cd embedded/board-firmware && cargo build --release   # real STM32F411 ELF (thumbv7em-none-eabihf)
cd tools/quiz_cli && cargo run -- --source embedded-questions --count 15 --seed 7   # ratatui TUI (press l for References Library)

# Sort benchmark (ARM64 Linux/NEON)
cd sort-bench
python3 generate.py -n 1000000 -o numbers.bin
./run_parallel_rs.sh 1000000 5

# Grade your own submissions (LeetCode 292 problems)
./grader/grade init --track easy_medium   # copies skeletons to submissions/
./grader/grade grade --problem 1          # compile + test + hints
./grader/grade selfcheck                  # verify grader works

# 300-Project Master Catalogue (Tiers 0–5, Tier God, LC, Algorithms HoF)
./catalogue/project_grader/pgrade list --tier tier0
./catalogue/project_grader/pgrade info ALG-13
./catalogue/project_grader/pgrade hint 0.07 --level 1
./catalogue/project_grader/pgrade init --project 0.07
./catalogue/project_grader/pgrade grade --project 0.07
./catalogue/project_grader/pgrade selfcheck --jobs 4

# Web Studio (Rust -> WASM, local build and preview)
rustup target add wasm32-unknown-unknown
./web/build.sh
python3 -m http.server 8080 --directory web/dist

# Docs check (from repo root)
python3 scripts/check_docs.py
```

See each folder's `README.md` for details and learning paths.
