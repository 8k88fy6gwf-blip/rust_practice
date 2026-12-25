# Rust References — Curated Master List

A curated, practical list of the best Rust references for interviews, embedded/robotics, systems performance, async/web, algorithms, tooling, and community learning. The `tools/quiz_cli` TUI embeds this file and exposes it as **Library / References** (press `l` in the TUI).

---

## This repository

- [ROADMAP.md](ROADMAP.md) — 12-week Rust proficiency roadmap: phases, weekly rhythm, specialization tracks, mastery rubric.
- [interview/RUST_LANGUAGE_GUIDE.md](interview/RUST_LANGUAGE_GUIDE.md) — ownership, lifetimes, traits, smart pointers, concurrency, async, unsafe/FFI study guide.
- [interview/QUESTIONS.md](interview/QUESTIONS.md) — 60+ Rust interview Q&A cards (also in the quiz TUI).
- [interview/EXERCISES.md](interview/EXERCISES.md) — runnable language exercises.
- [leetcode/README.md](leetcode/README.md) — 100 Hard problems + easy/medium ladder; problem table and study system.
- [leetcode/HINTS.md](leetcode/HINTS.md) — hints, patterns, Rust twists, reuse notes for all 100 Hard problems.
- [leetcode/docs/README.md](leetcode/docs/README.md) — deep dives: DP, graphs, monotonic structures, design, tries/automata, bitmask/digit math, geometry/sweep, backtracking/greedy, Rust patterns.
- [leetcode/EASY_MEDIUM_LADDER.md](leetcode/EASY_MEDIUM_LADDER.md) — structured Easy/Medium practice ladder with patterns.
- [grader/README.md](grader/README.md) — local grader for all 292 problems: skeletons, hidden tests, time targets, hints; `grader/IMPLEMENTATION.md` explains internals.
- [embedded/README.md](embedded/README.md) — Embedded Rust & Robotics curriculum: 8 deep-dive guides, 12-week projects, simulation lab, drivers, firmware template, board firmware, ROS 2 bridge.
- [embedded/08_advanced_topics.md](embedded/08_advanced_topics.md) — FOC/BLDC, perception/SLAM/ML, drones/MAVLink, RTOS/multi-core, verification, hardware bring-up notebooks.
- [sort-bench/JOURNEY.md](sort-bench/JOURNEY.md) — CPU/memory/SIMD optimization course (bubble vs merge, NEON, cache, profiling, measurement rigor).
- [sort-bench/RUST_TECHNIQUES.md](sort-bench/RUST_TECHNIQUES.md) — Rust-specific performance techniques from the sorting optimization campaign.
- [tools/quiz_cli/DESIGN.md](tools/quiz_cli/DESIGN.md) — research-backed ratatui TUI design plan, reviews, and implementation notes.
- [catalogue/README.md](catalogue/README.md) — 200-Project Must-Do Rust Projects Master Catalogue across 9 tiers (Tier 0–5, Tier God, LeetCode Tier, Algorithms HoF) with exercises, progressive hints, references, and `pgrade` grader.
- [catalogue/REFERENCES.md](catalogue/REFERENCES.md) — curated RFCs, papers, specs, and crate bibliography mapped to all 200 catalogue projects.

## Official documentation & books

- [The Rust Programming Language ("The Book")](https://doc.rust-lang.org/book/) — canonical introduction to Rust; start here.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — runnable examples for nearly every language feature.
- [The Rust Reference](https://doc.rust-lang.org/reference/) — precise language semantics, grammar, type layout, items, expressions.
- [Standard Library API docs](https://doc.rust-lang.org/std/) — authoritative docs for `std` collections, traits, sync, time, etc.
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) — unsafe Rust: aliasing, lifetimes, ownership, concurrency, FFI, subtyping.
- [The Unstable Book](https://doc.rust-lang.org/unstable-book/) — nightly features and their tracking status.
- [The Cargo Book](https://doc.rust-lang.org/cargo/) — packages, workspaces, features, profiles, build scripts, publishing, registries.
- [The rustc Book](https://doc.rust-lang.org/rustc/) — compiler flags, targets, codegen options, lints.
- [Clippy Documentation](https://doc.rust-lang.org/clippy/) — lint list, categories, configuration, `-D warnings` workflows.
- [The rustdoc Book](https://doc.rust-lang.org/rustdoc/) — documentation comments, doctests, intra-doc links, doc attributes.
- [The rustc Dev Guide](https://rustc-dev-guide.rust-lang.org/) — how rustc works: HIR/MIR/LLVM, query system, contributing.
- [The Rust Style Guide](https://doc.rust-lang.org/style-guide/) — formatting conventions, imports, comments, expressions.
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) — naming, traits, ergonomics, safety, documentation, ecosystem conventions.
- [The Rust Performance Book](https://nnethercote.github.io/perf-book/) — profiling, allocations, inlining, bounds checks, hashing, build configuration.
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) — idiomatic patterns and anti-patterns.
- [Effective Rust](https://www.lurklurk.org/effective-rust/) — 50+ actionable items for idiomatic, robust Rust.
- [Rustlings](https://github.com/rust-lang/rustlings/) — small compiler-guided exercises for syntax and ownership.
- [Comprehensive Rust](https://google.github.io/comprehensive-rust/) — multi-day Rust course covering fundamentals, concurrency, async, embedded, Android.
- [100 Exercises to Learn Rust](https://rust-exercises.com/) — structured hands-on learning path from basics to advanced topics.
- [Rust Cookbook](https://rust-lang-nursery.github.io/rust-cookbook/) — practical recipes for common tasks.
- [Programming Rust (O'Reilly)](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/) — deep systems-oriented Rust book.
- [Rust in Action (Manning)](https://www.manning.com/books/rust-in-action) — systems programming projects (memory, networking, OS, embedded).
- [Zero To Production In Rust](https://www.zero2prod.com/) — building production backend services in Rust.
- [Rust for Rustaceans (No Starch)](https://nostarch.com/rust-rustaceans) — intermediate/advanced idioms, traits, async, unsafe, FFI.
- [Rust Atomics and Locks (free online)](https://marabos.nl/atomics/) — memory ordering, atomics, locks, concurrency internals by Mara Bos.
- [The Rust Playground](https://play.rust-lang.org/) — quick experiments, sharing snippets, Miri/Clipy/assembly views.

## Language depth, ownership & patterns

- [The Rustonomicon — Ownership & Lifetimes](https://doc.rust-lang.org/nomicon/ownership.html) — deeper model behind borrowing and lifetime relationships.
- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — practical ownership, `Box`, `Rc`, `RefCell`, unsafe pointers via linked lists.
- [Constructors, Conventions & Clippy](https://rust-lang.github.io/api-guidelines/) — designing idiomatic public APIs.
- [Rust Reference — Type Layout](https://doc.rust-lang.org/reference/type-layout.html) — repr, alignment, niche optimization, FFI layout rules.
- [Rust Reference — Trait Objects](https://doc.rust-lang.org/reference/types/trait-object.html) — dyn compatibility, object safety, vtables.
- [Unsafe Code Guidelines](https://rust-lang.github.io/unsafe-code-guidelines/) — working notes on validity, aliasing, and layout invariants.
- [Rust Unofficial Design Patterns](https://rust-unofficial.github.io/patterns/) — typestate, RAII guards, newtype, extension traits, etc.
- [Ferrous Systems — Training & Blog](https://ferrous-systems.com/blog/) — deep posts on embedded, safety, Rust training, and tooling.

## Async, concurrency & networking

- [Asynchronous Programming in Rust (Async Book)](https://rust-lang.github.io/async-book/) — futures, executors, `Pin`, streams, async patterns.
- [Tokio Documentation](https://docs.rs/tokio/latest/tokio/) — async runtime API: tasks, timers, sync, IO, channels.
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial) — hands-on async server/client, framing, shared state, graceful shutdown.
- [Futures Crate Docs](https://docs.rs/futures/latest/futures/) — combinators, streams, executors, `join!`/`select!`.
- [Rust Atomics and Locks](https://marabos.nl/atomics/) — locks, atomics, memory ordering, concurrent data structures.
- [std::sync Module Docs](https://doc.rust-lang.org/std/sync/) — `Arc`, `Mutex`, `RwLock`, atomics, channels, barriers.
- [Rayon Docs](https://docs.rs/rayon/latest/rayon/) — data-parallel iterators and work-stealing.
- [Crossbeam Docs](https://docs.rs/crossbeam/latest/crossbeam/) — lock-free structures, scoped threads, channels, epoch GC.
- [Loom Docs](https://docs.rs/loom/latest/loom/) — model-checking concurrent Rust code for ordering/race bugs.
- [Tower Docs](https://docs.rs/tower/latest/tower/) — service abstractions, layers, middleware, timeouts, retries, load shedding.
- [Hyper Docs](https://docs.rs/hyper/latest/hyper/) — low-level HTTP client/server, HTTP/1 & HTTP/2.
- [Axum Docs](https://docs.rs/axum/latest/axum/) — ergonomic async web framework built on Tokio/Hyper/Tower.
- [Actix Web](https://actix.rs/) — high-performance web framework documentation.
- [Rocket](https://rocket.rs/) — type-safe web framework with guarded routes and templating.
- [Serde](https://serde.rs/) — serialization/deserialization framework, data formats, attributes.
- [SQLx](https://docs.rs/sqlx/latest/sqlx/) — async SQL with compile-time checked queries (Postgres/MySQL/SQLite).
- [Diesel](https://diesel.rs/) — safe, extensible ORM/query builder.
- [SeaORM](https://www.sea-orm.io/) — async ORM for Rust.
- [Tracing Docs](https://docs.rs/tracing/latest/tracing/) — structured, async-aware instrumentation and spans.
- [Tonic Docs](https://docs.rs/tonic/latest/tonic/) — gRPC over HTTP/2 in Rust.
- [Quinn Docs](https://docs.rs/quinn/latest/quinn/) — QUIC transport implementation.

## Embedded Rust & robotics

- [The Embedded Rust Book](https://docs.rust-embedded.org/book/) — `no_std`, HALs, interrupts, debugging, DMA, async on MCUs.
- [Embedded Rust Discovery Book](https://docs.rust-embedded.org/discovery/) — hands-on microcontroller course with a board.
- [The Embedded Rust WG](https://www.rust-embedded.org/) — ecosystem docs, newsletter, tools, and standards.
- [Awesome Embedded Rust](https://github.com/rust-embedded/awesome-embedded-rust) — curated HALs, drivers, runtimes, boards, tools.
- [Embassy Book](https://embassy.dev/book/) — async embedded executor, timers, HALs, networking, USB, bootloaders.
- [RTIC Book](https://rtic.rs/) — Real-Time Interrupt-driven Concurrency framework with compile-time resource ceilings.
- [embedded-hal Docs](https://docs.rs/embedded-hal/latest/embedded_hal/) — portable blocking traits: GPIO, I2C, SPI, PWM, ADC, delays.
- [embedded-hal-async Docs](https://docs.rs/embedded-hal-async/latest/embedded_hal_async/) — async trait counterparts for Embassy-style drivers.
- [probe-rs](https://probe.rs/) — flashing, debugging, RTT, and target support for ARM/RISC-V MCUs.
- [defmt Docs](https://docs.rs/defmt/latest/defmt/) — deferred, compact embedded logging over RTT.
- [heapless Docs](https://docs.rs/heapless/latest/heapless/) — fixed-capacity, allocation-free collections.
- [flip-link](https://github.com/knurling-rs/flip-link) — stack-overflow protection by relocating the stack below RAM.
- [RTIC Monotonics](https://docs.rs/rtic-monotonics/latest/rtic_monotonics/) — hardware timer monotonic implementations for RTIC.
- [Embassy Executor Docs](https://docs.rs/embassy-executor/latest/embassy_executor/) — executor, tasks, interrupt executors, spawner.
- [Embassy Time Docs](https://docs.rs/embassy-time/latest/embassy_time/) — timers, instants, durations, tick rates.
- [Embassy Sync Docs](https://docs.rs/embassy-sync/latest/embassy_sync/) — channels, signals, watch, pubsub, async mutexes.
- [Embedded Graphics](https://docs.rs/embedded-graphics/latest/embedded_graphics/) — 2D drawing primitives for displays.
- [nalgebra](https://nalgebra.org/) — linear algebra, geometry, quaternions, fixed-size matrices (host + `no_std`).
- [glam](https://docs.rs/glam/latest/glam/) — fast, SIMD-friendly vector/matrix/quaternion math.
- [Rapier](https://rapier.rs/) — 2D/3D rigid-body physics and collision detection.
- [Parry](https://parry.rs/) — 2D/3D collision detection library powering Rapier.
- [ros2_rust (rclrs)](https://github.com/ros2-rust/ros2_rust) — Rust bindings for ROS 2 client library.
- [roslibrust Docs](https://docs.rs/roslibrust/latest/roslibrust/) — Rust ROS 1/2 client via rosbridge WebSocket.
- [micro-ROS](https://micro.ros.org/) — ROS 2 on microcontrollers.
- [Zenoh](https://zenoh.io/) — low-overhead pub/sub/query protocol with ROS 2 bridge; Rust-native.
- [Rerun](https://rerun.io/) — visualization/logging for robotics, point clouds, transforms, time series.
- [Ferrocene](https://ferrocene.dev/) — qualified Rust toolchain for safety-critical systems.
- [Ferrous Systems Blog](https://ferrous-systems.com/blog/) — embedded Rust, training, safety, tooling articles.

## Algorithms & data structures

- [TheAlgorithms/Rust](https://github.com/TheAlgorithms/Rust) — educational implementations of common algorithms in Rust.
- [rust-algorithms](https://github.com/rust-algorithms/rust-algorithms) — algorithm and data-structure implementations with tests.
- [cp-algorithms](https://cp-algorithms.com/) — competitive programming algorithms (language-agnostic, pairs with Rust solutions).
- [std::collections Docs](https://doc.rust-lang.org/std/collections/) — `Vec`, `HashMap`, `BTreeMap`, `BinaryHeap`, `VecDeque`, `LinkedList`.
- [Petgraph Docs](https://docs.rs/petgraph/latest/petgraph/) — graph data structures and algorithms (BFS, DFS, Dijkstra, SCC, etc.).
- [IndexMap Docs](https://docs.rs/indexmap/latest/indexmap/) — hash map preserving insertion order.
- [hashbrown Docs](https://docs.rs/hashbrown/latest/hashbrown/) — high-performance SwissTable-based hash maps.
- [SmallVec Docs](https://docs.rs/smallvec/latest/smallvec/) — inline small-vector optimization.
- [itertools Docs](https://docs.rs/itertools/latest/itertools/) — extra iterator adaptors and combinators.
- [rand Docs](https://docs.rs/rand/latest/rand/) — random number generators and distributions.
- [num-traits Docs](https://docs.rs/num-traits/latest/num_traits/) — numeric traits and generic math.
- [Ordered Float Docs](https://docs.rs/ordered-float/latest/ordered_float/) — total-order float wrappers for sorting/maps.

## Performance, systems & unsafe

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/) — practical optimization techniques and profiling guidance.
- [Criterion.rs Book](https://bheisler.github.io/criterion.rs/book/) — statistically rigorous benchmarking.
- [Compiler Explorer (godbolt.org)](https://godbolt.org/) — inspect optimized assembly across compilers and flags.
- [perf Wiki](https://perfwiki.github.io/main/) — Linux `perf` profiling, sampling, counters, flame graphs.
- [Flame Graph](https://github.com/flamegraph-rs/flamegraph) — easy flame graphs for Rust/Cargo binaries.
- [cargo-bloat](https://github.com/RazrFalcon/cargo-bloat) — find what takes space in compiled binaries.
- [cargo-asm](https://github.com/gnzlbg/cargo-asm) — inspect generated assembly for functions.
- [Miri](https://github.com/rust-lang/miri) — undefined-behavior detector/interpreter for Rust.
- [Rustonomicon](https://doc.rust-lang.org/nomicon/) — unsafe invariants, FFI, concurrency, aliasing.
- [Unsafe Code Guidelines](https://rust-lang.github.io/unsafe-code-guidelines/) — validity/aliasing/layout guidance.
- [Kani Rust Verifier](https://model-checking.github.io/kani/) — bounded model checking/proofs for Rust code.
- [Cargo Fuzz Book](https://rust-fuzz.github.io/book/) — coverage-guided fuzzing for Rust.
- [RustSec Advisory Database](https://rustsec.org/) — security advisories for Rust crates.
- [cargo-udeps](https://github.com/est31/cargo-udeps) — find unused dependencies.
- [cargo-deny](https://embarkstudios.github.io/cargo-deny/) — license, advisory, duplicate, and ban checks.
- [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) — audit Cargo.lock against RustSec advisories.
- [Cargo Profiles Reference](https://doc.rust-lang.org/cargo/reference/profiles.html) — opt-level, LTO, codegen-units, panic, strip, incremental.
- [Rust Reference — Inline Assembly](https://doc.rust-lang.org/reference/inline-assembly.html) — `asm!` syntax and constraints.

## Testing, safety & tooling

- [Rust Testing Reference](https://doc.rust-lang.org/rustc/tests/) — test harness, `#[test]`, test attributes, output formats.
- [Rust Fuzz Book](https://rust-fuzz.github.io/book/) — `cargo-fuzz`, libFuzzer, structure-aware fuzzing.
- [Proptest Book](https://proptest-rs.github.io/proptest/intro.html) — property-based testing and shrinking.
- [Insta Snapshots](https://insta.rs/) — snapshot testing for CLI/TUI/data outputs.
- [trybuild Docs](https://docs.rs/trybuild/latest/trybuild/) — compile-fail tests for macros and type-level invariants.
- [cargo-nextest](https://nexte.st/) — fast, feature-rich test runner.
- [cargo-mutants](https://mutants.rs/) — mutation testing to verify test effectiveness.
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) — detect semver-breaking API changes.
- [rust-analyzer](https://rust-analyzer.github.io/) — IDE/LSP, refactors, inlay hints, macro expansion.
- [rustfmt](https://github.com/rust-lang/rustfmt) — official formatting tool and configuration.
- [Clippy Lint List](https://rust-lang.github.io/rust-clippy/master/) — searchable lints with examples.
- [Bacon](https://dystroy.org/bacon/) — background code checker for tests/clippy/run.
- [cargo-watch](https://github.com/watchexec/cargo-watch) — rerun Cargo commands on file changes.
- [sccache](https://github.com/mozilla/sccache) — shared compilation cache.
- [Rustup Book](https://rust-lang.github.io/rustup/) — toolchains, targets, components, overrides.
- [crates.io](https://crates.io/) — official crate registry.
- [docs.rs](https://docs.rs/) — automatically built documentation for crates.
- [lib.rs](https://lib.rs/) — alternative crate browsing, rankings, and categories.
- [RustSec](https://rustsec.org/) — security advisories, database, tooling.
- [Ferrocene](https://ferrocene.dev/) — qualified Rust compiler/toolchain for safety standards.

## Crates & ecosystem

- [Serde](https://serde.rs/) — serialization framework and data formats.
- [Tokio](https://tokio.rs/) — async runtime and networking.
- [Clap](https://docs.rs/clap/latest/clap/) — ergonomic command-line argument parsing.
- [Ratatui](https://ratatui.rs/) — terminal UI library (used by this repo's `quiz_cli`).
- [Crossterm](https://docs.rs/crossterm/latest/crossterm/) — cross-platform terminal manipulation backend.
- [Anyhow](https://docs.rs/anyhow/latest/anyhow/) — flexible application error handling.
- [thiserror](https://docs.rs/thiserror/latest/thiserror/) — derive macro for library error types.
- [tracing](https://docs.rs/tracing/latest/tracing/) — structured async-aware logging/spans.
- [regex](https://docs.rs/regex/latest/regex/) — fast regular expressions.
- [nom](https://docs.rs/nom/latest/nom/) — parser combinators.
- [winnow](https://docs.rs/winnow/latest/winnow/) — modern parser combinator library.
- [pest](https://pest.rs/) — PEG parser generator.
- [bytes](https://docs.rs/bytes/latest/bytes/) — efficient byte buffers for networking.
- [smallvec](https://docs.rs/smallvec/latest/smallvec/) — inline storage vectors.
- [heapless](https://docs.rs/heapless/latest/heapless/) — fixed-capacity collections for embedded/no-alloc.
- [embedded-hal](https://docs.rs/embedded-hal/latest/embedded_hal/) — hardware abstraction traits.
- [embassy-executor](https://docs.rs/embassy-executor/latest/embassy_executor/) — async embedded executor.
- [defmt](https://docs.rs/defmt/latest/defmt/) — embedded deferred logging.
- [probe-rs](https://probe.rs/) — embedded flashing/debugging toolkit.
- [criterion](https://docs.rs/criterion/latest/criterion/) — benchmarking harness.
- [proptest](https://docs.rs/proptest/latest/proptest/) — property-based testing.
- [loom](https://docs.rs/loom/latest/loom/) — concurrency model checker.
- [nalgebra](https://nalgebra.org/) — linear algebra and geometry.
- [glam](https://docs.rs/glam/latest/glam/) — fast vector/matrix math.
- [rapier](https://rapier.rs/) — physics engines for robotics/games.
- [rerun](https://rerun.io/) — robotics visualization/logging.
- [mavlink crate](https://docs.rs/mavlink/latest/mavlink/) — MAVLink protocol implementation for drones.
- [socketcan](https://docs.rs/socketcan/latest/socketcan/) — Linux CAN bus access from Rust.

## Community & learning

- [Rust Users Forum](https://users.rust-lang.org/) — friendly Q&A and design discussions.
- [Rust Internals Forum](https://internals.rust-lang.org/) — language/library design discussions.
- [Rust Subreddit](https://www.reddit.com/r/rust/) — news, releases, project showcases.
- [This Week in Rust](https://this-week-in-rust.org/) — weekly newsletter of releases, crates, articles, jobs.
- [Rust Blog](https://blog.rust-lang.org/) — official release announcements and roadmap updates.
- [Rust Events](https://www.rust-lang.org/community/events) — conferences, meetups, and community events.
- [Rust Foundation](https://foundation.rust-lang.org/) — governance, funding, and community initiatives.
- [Rust Embedded Matrix/Discord](https://www.rust-embedded.org/) — embedded working group community links.
- [Shuttle / Rust Cheatsheets](https://cheats.rs/) — Rust language cheat sheet (syntax, types, traits, ecosystem).
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust) — giant curated list of crates, tools, and resources.
- [Awesome Ratatui](https://github.com/ratatui/awesome-ratatui) — TUI apps, widgets, and tutorials.
- [Rustacean Station Podcast](https://rustacean-station.org/) — interviews with Rust maintainers and teams.
- [Jon Gjengset YouTube](https://www.youtube.com/c/JonGjengset) — deep Rust streams/courses (ownership, async, atomics, performance).
- [Rust Exercises](https://rust-exercises.com/) — 100 exercises from basics to advanced Rust.
