# Rust Proficiency Roadmap

A recommended, project-backed path to becoming genuinely proficient in Rust — strong enough for technical interviews at big and small companies and for shipping real Rust software. Every step points to concrete files, exercises, theory, and self-checks in this repository.

> **How to use this roadmap:** work top to bottom (or jump to the phase matching your level), keep a weekly rhythm, and do not skip the *Build* and *Prove* items: reading and solving are not enough — you must write code, explain it aloud, and verify it. Track progress in [`leetcode/PROGRESS_TRACKER.md`](leetcode/PROGRESS_TRACKER.md) and pull prompts from [`tools/quiz_cli`](tools/quiz_cli/README.md).

---

## End goals ("done" looks like this)

By the end you should be able to:

1. **Write idiomatic Rust fluently** — ownership/borrowing/lifetimes internalized, traits/generics/iterators/error handling used naturally, minimal unnecessary clones, comfortable with `unsafe` soundness boundaries.
2. **Solve algorithm problems under time pressure** — recognize patterns in minutes, write compile-clean Rust, derive correct complexity, test edge cases, explain trade-offs.
3. **Design and build real programs** — CLI/library with tests, async Tokio service, Axum/Serde JSON API, concurrency with `Mutex`/channels/atomics, persistence, configuration, error handling.
4. **Reason about Rust internals & systems** — `Send`/`Sync`, memory ordering, async futures/`Pin`/Waker, allocator/cache/SIMD/performance, LLVM codegen enough to diagnose issues.
5. **Go deep in a specialization (e.g., embedded Rust & robotics)** — build real firmware/robots with safety, timing discipline, tests, and measured results; see [`embedded/README.md`](embedded/README.md).
6. **Interview effectively** — clear think-aloud problem solving, strong Rust language answers, project storytelling, mock-interview scores trending upward, CI-green GitHub portfolio.

---

## Learning path at a glance

```text
Phase 0  Orientation & tooling                 (2–3 days)
Phase 1  Rust fundamentals                     (Weeks 1–2)
Phase 2  Ownership, traits, smart pointers     (Weeks 3–4)
Phase 3  Algorithms & data structures          (Weeks 5–8)
Phase 4  Concurrency, async, web services      (Weeks 9–10)
Phase 5  Systems, performance, unsafe/FFI      (Week 11)
Phase 6  Interview mastery & portfolio capstone(Week 12+)
```

Total paced plan: **12 weeks** (≈10–12 h/week); compress to 6–8 weeks if full-time or already experienced; stretch if working full-time. Every phase has a *Read*, *Practice*, *Build*, and *Prove* component.

---

## Phase 0 — Orientation & Tooling (2–3 days)

**Read**
- Root [`README.md`](README.md) quick start; run every crate's tests:
  `leetcode`, `leetcode/easy_medium`, `interview`, `projects/task-cli`, `projects/tokio-service`, `projects/web-api`, `tools/quiz_cli`, `sort-bench`.
- Skim [`interview/RUST_LANGUAGE_GUIDE.md`](interview/RUST_LANGUAGE_GUIDE.md) table of contents and [`leetcode/HINTS.md`](leetcode/HINTS.md) header/pattern index.
- Check CI: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) and run `python3 scripts/check_docs.py`.

**Practice**
- Install/verify tooling: `rustc`, `cargo`, `rustfmt`, `clippy`; read `cargo --help`, run `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` in one crate.
- Run `cargo run` in `tools/quiz_cli` with `--source questions --count 5` to see how recall sessions work.
- Set up your workspace: clone/sync repo, create a branch for your own solutions, configure editor with rust-analyzer (if available).

**Prove**
- [ ] All crate tests pass locally.
- [ ] You can create a new Cargo binary/library crate from memory (`cargo new`, tests, release build).
- [ ] You know where each repo document lives and when to use it (theory vs hints vs roadmap vs walkthroughs).

---

## Phase 1 — Rust Fundamentals (Weeks 1–2)

**Concepts:** ownership, move vs copy, borrowing rules, `&mut` aliasing, lifetimes & elision, `String` vs `&str`, `Vec`/slices, `Option`/`Result`, iterators/closures, `HashMap`/`HashSet`, `BinaryHeap`, sorting/partitioning, modules/crates.

**Read**
- [`interview/RUST_LANGUAGE_GUIDE.md`](interview/RUST_LANGUAGE_GUIDE.md) §1–§5 (ownership, traits, smart pointers intro, errors, iterators).
- [`interview/QUESTIONS.md`](interview/QUESTIONS.md) questions 1–40 (answer out loud first).
- [`leetcode/docs/rust_patterns.md`](leetcode/docs/rust_patterns.md) §1–§2, §5–§6.

**Practice (code)**
- `interview/src/ownership.rs`, `errors.rs`, `iterators.rs` — read and extend the tests.
- Easy/Medium ladder:
  - Week 1: `leetcode/easy_medium/src/arrays.rs` + `strings_stack.rs` problem sets (sections 1–2 of [`leetcode/EASY_MEDIUM_LADDER.md`](leetcode/EASY_MEDIUM_LADDER.md)), aiming for 3–5 problems/day.
  - Week 2: `linked.rs`, `trees.rs` basics; write your own solutions in a scratch file before reading crate code.
- [`interview/EXERCISES.md`](interview/EXERCISES.md) Exercises 1–10 (ownership/lifetimes, traits, error enums, iterator pipelines, closures). Type them without copying.
- Daily: 10 minutes of `quiz_cli --source cards` and `--source questions`; add misses to `leetcode/POSTMORTEM.md`.

**Build**
- Solve every problem in `arrays.rs` and `strings_stack.rs` yourself in a fresh crate or scratch module with unit tests. Compare with the crate afterward; list 3 idioms you learned (e.g., `partition_point`, `entry`, `split_at_mut`).

**Prove / milestones**
- [ ] Explain move/copy, borrow rules, lifetime elision, and `'static` without notes.
- [ ] Write branchy→branchless min/max and an iterator chain that compiles first try.
- [ ] Complete 40+ Easy/Medium ladder problems with tests passing.
- [ ] Score ≥80% on `QUESTIONS.md` 1–40 (`quiz_cli --source questions --count 40`).

---

## Phase 2 — Ownership Mastery, Traits, Generics, Smart Pointers (Weeks 3–4)

**Concepts:** structs/enums/pattern matching, traits & default/blanket/provided methods, generics vs `dyn Trait`, object safety, operator/index traits, `Box`/`Rc`/`Arc`/`Cell`/`RefCell`/`Weak`/`Cow`, error design (`Error`, `From`, `?`), `Display` vs `Debug`.

**Read**
- Guide §2–§4.
- Questions 13–35.
- [`leetcode/docs/rust_patterns.md`](leetcode/docs/rust_patterns.md) §1–§4 (trees/lists/arena/Cow).

**Practice**
- `interview/src/traits.rs`, `smart_pointers.rs`.
- Ladder: `linked.rs`, `trees.rs`, `design.rs` sections; 3–5 problems/day.
- Exercises 6, 7, 17 (Rc tree vs arena, generic cache, trait-based library API).
- Implement an LRU cache twice: once with `HashMap`+`BTreeMap`, once with an arena-based doubly linked list; compare complexity/ownership friction.

**Build**
- Extend `projects/task-cli` with a `trait Storage { load/save }` + file and in-memory implementations, or write a small generic library with doc tests.
- Refactor one tree/list problem from `Vec`/recursive helpers to a real pointer-based implementation with tests.

**Prove / milestones**
- [ ] Explain static vs dynamic dispatch, object safety, orphan rule, associated types.
- [ ] Know when to choose `Rc<RefCell<T>>` vs arena indices; can explain borrow panics.
- [ ] Complete 60+ ladder problems; finish linked/tree ladders.
- [ ] Score ≥85% on questions 13–35 and trade-off questions in mocks.

---

> **Grading your own work:** For every problem in both tracks, write your solution in [`submissions/`](submissions/README.md) (use `./grader/grade init ...`) and grade it with `./grader/grade grade`. Full usage/hints: [`grader/README.md`](grader/README.md).

## Phase 3 — Algorithms & Data Structures (Weeks 5–8)

**Read**
- [`leetcode/docs/`](leetcode/docs/README.md) deep dives: DP, graphs, monotonic/search, data structures, strings/tries/automata, bitmask/digit math, geometry/sweep, backtracking/greedy/games.
- [`leetcode/HINTS.md`](leetcode/HINTS.md) pattern index; [`leetcode/walkthroughs/`](leetcode/walkthroughs/README.md) (all 100 Hard problems have walkthroughs now).
- [`leetcode/EASY_MEDIUM_LADDER.md`](leetcode/EASY_MEDIUM_LADDER.md) sections 4–8 (trees/graphs/DP/backtracking).

**Practice**
- Write your own solutions in `submissions/` and run the grader (`./grader/grade`) instead of reading reference implementations; use `./grader/grade hint <n>` only after 15–20 minutes.
- Ladder: finish remaining modules (`heaps_intervals.rs`, `graphs.rs`, `dp.rs`, `backtrack_bit_math.rs`), 3–5 problems/day. `leetcode/easy_medium` has all 192 runnable solutions + tests as reference.
- Hard problems: pick 2–3/week from `leetcode/src/`; 30–45 min timed attempt using `HINTS.md` only after 15–20 min; then read the walkthrough and write a full explanation in your own words.
- Weekly mock: [`leetcode/MOCK_SETS.md`](leetcode/MOCK_SETS.md); score with [`SCORECARDS.md`](leetcode/SCORECARDS.md); log misses in [`POSTMORTEM.md`](leetcode/POSTMORTEM.md).
- Daily: `quiz_cli --source cards --count 15`; review tracker in [`PROGRESS_TRACKER.md`](leetcode/PROGRESS_TRACKER.md).

**Build**
- Maintain a solutions branch/crate with your own implementations (not copying `leetcode/src/`) for at least 30 Hard problems.
- Write a short `ALGORITHM_NOTES.md` summarizing each pattern's invariant, complexity, Rust pitfalls, and two problems that use it.

**Prove / milestones**
- [ ] Complete ladder sections 4–8 (or all 192 if pacing allows).
- [ ] Solve 20–30 Hard problems without hints; write post-mortems for misses.
- [ ] Explain interval DP vs bitmask DP vs digit DP with a worked example each.
- [ ] Mock score ≥3.5 average across dimensions; median solve time within interview budget.

---

## Phase 4 — Concurrency, Async, Web Services (Weeks 9–10)

**Concepts:** threads, `Send`/`Sync`, `Mutex`/`RwLock`/`Condvar`, channels, atomics/memory ordering, scoped threads, futures/`Pin`/`Waker`, Tokio runtime/tasks/`select!`/cancellation/blocking pitfalls, Axum/Serde/HTTP, graceful shutdown, integration testing.

**Read**
- Guide §6–§7.
- Questions 41–56; exercises 11–15.
- [`sort-bench/RUST_TECHNIQUES.md`](sort-bench/RUST_TECHNIQUES.md) §4–§5 (pool, atomics, `UnsafeCell`).
- [`projects/tokio-service/README.md`](projects/tokio-service/README.md) and [`projects/web-api/README.md`](projects/web-api/README.md).

**Practice**
- Implement `BoundedQueue`, `parallel_map`, channel pipeline, atomic counter (interview crate tests) from scratch; run stress loops.
- Add features to `tokio-service` and `web-api`: TTL/expiry, `/stats` with `AtomicUsize`, JSON error middleware, request body limit, graceful drain with `JoinSet`, pagination/filtering, persistence with `sqlx`/file.
- Exercises 13 (publication protocol), 14 (manual future/executor), 15 (Tokio extension).

**Build**
- Ship a small complete service: `web-api` + persistence + tests + Dockerfile (optional) + README with architecture, failure modes, trade-offs, and load-test numbers. Or add a background worker task (channel + cancellation) to `tokio-service`.

**Prove / milestones**
- [ ] Explain `Send`/`Sync`, Mutex poisoning, why guards can't cross `.await`, `select!` cancellation.
- [ ] Write a race-free custom synchronization primitive with a happens-before argument (epoch barrier or one-shot publish).
- [ ] `tokio-service`/`web-api` tests pass; can explain task vs thread, backpressure, graceful shutdown.
- [ ] Complete ≥80% of concurrency/async Q&A cards without notes.

---

## Phase 5 — Systems, Performance, Unsafe & FFI (Week 11)

**Concepts:** memory layout/alignment, caches, branches/ILP, SIMD/NEON, profiling/hardware counters, data races, raw pointers/`UnsafeCell`/aliasing/soundness, FFI/`#[repr(C)]`, allocators, benchmarking methodology.

**Read**
- [`sort-bench/JOURNEY.md`](sort-bench/JOURNEY.md) (chronological optimization story).
- [`sort-bench/OPTIMIZATIONS.md`](sort-bench/OPTIMIZATIONS.md) Lessons 2–5, 8–15 (pipelines, caches, measurement, profiling, SIMD, compile craft, portability, UB).
- [`sort-bench/RUST_TECHNIQUES.md`](sort-bench/RUST_TECHNIQUES.md) §4, §6–§9 (unsafe, FFI, intrinsics, LLVM findings).
- [`sort-bench/C_TECHNIQUES.md`](sort-bench/C_TECHNIQUES.md) for C/POSIX contrasts.

**Practice**
- Run `sort-bench` labs from `OPTIMIZATIONS.md` (at least Labs 2, 4, 5, 6, 7, 8): branchless/ILP, SIMD, cache layout, parallel merge-path, disassembly diagnosis, profiling.
- Exercises 16 (safe wrapper around unsafe) and 13/14; inspect `sort-bench/sort_parallel.rs` and explain the P=8 kernel, epoch barrier, `UnsafeCell` soundness invariants.
- Write a microbenchmark comparing `Vec` indexes vs iterator, `HashMap` vs `BTreeMap` vs sorted `Vec`, `String` building vs `format!`, and `Arc<Mutex>` vs channels; profile with `perf stat` or fallback size sweeps.

**Build**
- Add a C-ABI exported function or small FFI wrapper (e.g., call `mmap`/`getpid` or expose a Rust function to C with `#[no_mangle] extern "C"`) and test it; document safety invariants.
- Optimize one of your own solutions with measured before/after (fresh inputs, paired ratios) and write a short optimization note.

**Prove / milestones**
- [ ] Explain uniqueness/exclusivity of references, `UnsafeCell`, raw pointer invariants, `unsafe impl Sync` obligations.
- [ ] Read assembly/symbol sizes enough to spot spills, alias checks, unvectorized loops.
- [ ] Explain memory ordering (`Relaxed`/`Acquire`/`Release`/`SeqCst`) with a concrete example.
- [ ] Complete an honest benchmark report with paired medians and timing-integrity review.

---

## Phase 6 — Interview Mastery & Portfolio Capstone (Week 12+)

**Weekly rhythm**
- 3–4 algorithm sessions (45 min timed) + review.
- 2 Rust-language quiz sessions (`quiz_cli --source questions`) + write short explanations.
- 1 full mock (`MOCK_SETS.md` full-loop format: coding + Rust + project).
- 1 project/capstone work session.
- 1 post-mortem + tracker update + spaced-repetition review.

**Interview loops to simulate**
- **Big tech:** 2 coding rounds (Medium/Hard) + Rust/deep-dive + system design + behavioral. Use `MOCK_SETS.md`, `SCORECARDS.md`, `interview/QUESTIONS.md`, project deep dives.
- **Rust-first companies:** ownership/lifetimes/unsafe/concurrency/async deep dive + live extension of `tokio-service`/`web-api` + code review exercise.
- **Startups/small companies:** take-home (extend `task-cli` or `web-api` with tests + README), practical Rust questions, reading unfamiliar code, feature extension live.

**Capstone checklist (portfolio readiness)**
- [ ] 2+ polished projects with READMEs, tests, CI, architecture/trade-off notes: `sort-bench`, `task-cli`, `tokio-service`, `web-api` (choose/deepen).
- [ ] `leetcode` (100 Hard) + `easy_medium` (192 ladder) + `interview` crate all green in CI; your own solutions/branch demonstrating independent work.
- [ ] One open-source contribution or issue/PR write-up (optional but valuable): pick a small crate, fix docs/tests/bug, engage in review; record what you learned.
- [ ] System-design notes for Rust services: caching, queues/backpressure, rate limiting, observability (tracing/metrics), graceful shutdown, DB persistence, failure modes.
- [ ] Final mock scores ≥4/5 across coding, Rust language, projects/system design, communication.
- [ ] Behavioral stories (STAR): hardest bug (e.g., pool race or Rust codegen alias fallback), performance win (sort-bench), disagreement/learning, ownership of a project.

---

## Daily & weekly routine (concrete)

| When | What | Time |
|---|---|---|
| Daily | `quiz_cli --source cards --count 15` + review missed | 10–15 min |
| Daily | 1–2 ladder/Hard problems with timer + test-first | 45–90 min |
| Daily | Read one deep-dive section / guide section, write 3 bullet notes | 15 min |
| Weekly | 1–2 mock sets, fill `SCORECARDS.md` + `POSTMORTEM.md` | 90–120 min |
| Weekly | Project/capstone extension with tests, keep CI green | 90 min |
| Weekly | Update `PROGRESS_TRACKER.md`, schedule spaced repetition | 10 min |

---

## Specialization tracks (after core proficiency)

| Track | Focus | Repo leverage |
|---|---|---|
| **Backend / web** | Axum/Tokio production patterns, serde, sqlx/Postgres, tracing, auth, rate limiting, Docker, load testing | Extend `web-api`: DB persistence, auth middleware, metrics, pagination, OpenAPI, deploy |
| **Embedded Rust & Robotics** | `no_std` firmware, HAL/drivers, interrupts, Embassy/RTIC, DMA/timing, motor control, kinematics/control/estimation, SLAM/Nav2, ROS 2/Zenoh, CAN/actuators, safety, HIL | Dedicated [`embedded/`](embedded/README.md): 8 deep-dive guides + 12-week project ladder + [`sim/`](embedded/sim/README.md) (86 tests, no_std core, arm/planning/EKF/particle filter/noise), [`drivers/`](embedded/drivers/README.md) (AS5600/MPU6050/ICM-42688), [`firmware-template/`](embedded/firmware-template/README.md) (protocol/safety/PWM/wheel control), [`board-firmware/`](embedded/board-firmware/README.md) (flashable STM32F411 ELF), [`ros2-bridge/`](embedded/ros2-bridge/README.md) (fake-hardware + UDP transport), and embedded Q&A/flashcards in the ratatui `quiz_cli` TUI |
| **Systems / performance** | SIMD/NEON/SVE, atomics, allocators, profiling, FFI, embedded `no_std` | `sort-bench` labs, unsafe/FFI exercises, NEON→SVE/x86 port, allocator/cache experiments |
| **Systems tooling / CLI** | argument parsing, streaming I/O, error UX, cross-platform builds, packaging | Extend `task-cli`/`quiz_cli` with clap, JSON/TOML, config, distributions |
| **Open-source contributor** | read large codebases, tests, API review, community collaboration | Contribute to crates you use (tokio/axum/serde/clap), write design notes/PRs |

---

## Plateau / troubleshooting guide

- **Borrow checker keeps blocking you:** redesign data flow (indices/arenas, split borrows, collect then mutate, `split_at_mut`, `entry`, `take()`); study `linked.rs`/`sort_parallel.rs` patterns; avoid `clone()` as a reflex.
- **Algorithm timing out:** classify pattern first (constraints→target complexity), state invariant before coding, retry in 48h; use `POSTMORTEM.md` tags.
- **Interviews feel shaky:** increase timed mocks, practice think-aloud, review scorecards; do `quiz_cli` questions aloud.
- **Async confusion:** implement `interview/src/async_mini.rs` from scratch, read `tokio-service` flow, write a new endpoint with cancellation test.
- **Performance claims feel shaky:** follow Lesson 4 measurement protocol (fresh inputs, paired runs, medians, timing integrity, correctness checks).
- **Motivation dips:** ship a tiny feature daily; track streaks; teach a concept to someone else or write a short explainer.

---

## Repo map for each phase

| Need | Where |
|---|---|
| Language theory & Q&A | [`interview/RUST_LANGUAGE_GUIDE.md`](interview/RUST_LANGUAGE_GUIDE.md), [`QUESTIONS.md`](interview/QUESTIONS.md), [`EXERCISES.md`](interview/EXERCISES.md), [`interview/src/`](interview/src/lib.rs) |
| Daily algorithm practice ladder | [`leetcode/EASY_MEDIUM_LADDER.md`](leetcode/EASY_MEDIUM_LADDER.md), [`leetcode/easy_medium/`](leetcode/easy_medium/README.md), [`PROGRESS_TRACKER.md`](leetcode/PROGRESS_TRACKER.md) |
| Hard problems, hints, theory, walkthroughs | [`leetcode/src/`](leetcode/src/lib.rs), [`HINTS.md`](leetcode/HINTS.md), [`docs/`](leetcode/docs/README.md), [`walkthroughs/`](leetcode/walkthroughs/README.md) |
| Mock interviews & reflection | [`MOCK_SETS.md`](leetcode/MOCK_SETS.md), [`SCORECARDS.md`](leetcode/SCORECARDS.md), [`POSTMORTEM.md`](leetcode/POSTMORTEM.md), [`FLASHCARDS.md`](leetcode/FLASHCARDS.md) |
| Quiz/flashcard runner | [`tools/quiz_cli/`](tools/quiz_cli/README.md) |
| Solution grader & submissions | [`grader/README.md`](grader/README.md), [`submissions/README.md`](submissions/README.md), `./grader/grade` |
| Projects & async/web | [`projects/README.md`](projects/README.md), [`task-cli`](projects/task-cli/README.md), [`tokio-service`](projects/tokio-service/README.md), [`web-api`](projects/web-api/README.md) |
| 200-Project Master Catalogue | [`catalogue/README.md`](catalogue/README.md), [`HINTS.md`](catalogue/HINTS.md), [`EXERCISES.md`](catalogue/EXERCISES.md), [`REFERENCES.md`](catalogue/REFERENCES.md), [`PROGRESS_TRACKER.md`](catalogue/PROGRESS_TRACKER.md), `./catalogue/project_grader/pgrade` |
| Systems/performance/course | [`sort-bench/JOURNEY.md`](sort-bench/JOURNEY.md), [`OPTIMIZATIONS.md`](sort-bench/OPTIMIZATIONS.md), [`RUST_TECHNIQUES.md`](sort-bench/RUST_TECHNIQUES.md), [`C_TECHNIQUES.md`](sort-bench/C_TECHNIQUES.md) |
| Embedded Rust & robotics | [`embedded/README.md`](embedded/README.md), [`01_embedded_rust_fundamentals.md`](embedded/01_embedded_rust_fundamentals.md), [`02_embedded_rust_deep_dive.md`](embedded/02_embedded_rust_deep_dive.md), [`03_hardware_buses_and_drivers.md`](embedded/03_hardware_buses_and_drivers.md), [`04_robotics_foundations.md`](embedded/04_robotics_foundations.md), [`05_robotics_in_rust.md`](embedded/05_robotics_in_rust.md), [`06_projects_and_exercises.md`](embedded/06_projects_and_exercises.md), [`07_interview_review_resources.md`](embedded/07_interview_review_resources.md), [`08_advanced_topics.md`](embedded/08_advanced_topics.md), [`sim/`](embedded/sim/README.md), [`drivers/`](embedded/drivers/README.md), [`firmware-template/`](embedded/firmware-template/README.md), [`board-firmware/`](embedded/board-firmware/README.md), [`ros2-bridge/`](embedded/ros2-bridge/README.md), [`QUESTIONS.md`](embedded/QUESTIONS.md), [`FLASHCARDS.md`](embedded/FLASHCARDS.md) |
| CI & docs validation | [`.github/workflows/ci.yml`](.github/workflows/ci.yml), [`scripts/check_docs.py`](scripts/check_docs.py) |

---

## Mastery rubric (1–5)

| Area | 1 | 3 | 5 |
|---|---|---|---|
| Ownership & lifetimes | Fights borrow checker constantly | Solves with occasional clone/redesign | Designs APIs living happily under borrowck; explains variance/elision/NLL |
| Traits & generics | Uses simple traits | Writes generic bounds, impl blocks, dynamic dispatch appropriately | Designs object-safe traits, associated types, blanket impls, `impl Trait` boundaries |
| Error handling | `unwrap` everywhere | Custom error enums with `From`/`Display` | Library/API error design, partial updates, spans/chains, panic discipline |
| Collections & itertools | Knows Vec/HashMap | Chooses BTreeMap/heap/deque appropriately | Explains hashing, ordering contracts, allocation/cache/performance trade-offs |
| Concurrency | Basic threads/Mutex | Scoped threads, channels, atomics with sense of ordering | Designs lock-free/epoch protocols, proves happens-before, uses TSan/loom-style testing |
| Async/Tokio | Writes async fns | Spawns tasks, shared state, select/graceful shutdown, tests | Explains `Pin`/Waker/executor, cancellation safety, blocking pitfalls, backpressure |
| Unsafe/FFI | Avoids entirely | Writes small sound unsafe blocks | Encapsulates sound APIs, FFI ABI/layout, Miri/sanitizer/fuzz verification |
| Algorithms | Solves Easy | Medium fluently; knows core patterns | Hard under time pressure; proves invariants/complexity; picks alternatives |
| Systems/performance | Writes correct code | Understands caches/profiling/benchmarks | Roofline reasoning, SIMD/SIMD codegen, measurement rigor |
| Shipping/portfolio | Scripts | Tested CLI/library with docs | CI, integration tests, async service, architecture write-ups, OSS contributions |

**You are interview-ready when:** you score ≥4 across the areas relevant to your target roles, have 2–3 polished projects with tests/CI, solve medium-hard problems under time, and can explain your code and trade-offs without notes.

---

*Start today: run `python3 scripts/check_docs.py` and `cd leetcode && cargo test`, open [`interview/RUST_LANGUAGE_GUIDE.md`](interview/RUST_LANGUAGE_GUIDE.md), and pick your first ladder section in [`leetcode/EASY_MEDIUM_LADDER.md`](leetcode/EASY_MEDIUM_LADDER.md). Progress compounds daily.*
