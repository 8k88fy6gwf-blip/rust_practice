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
- [catalogue/README.md](catalogue/README.md) — 300-Project Must-Do Rust Projects Master Catalogue across 9 tiers (Tier 0–5, Tier God, LeetCode Tier, Algorithms HoF) with exercises, progressive hints, references, and `pgrade` grader.
- [catalogue/REFERENCES.md](catalogue/REFERENCES.md) — curated RFCs, papers, specs, and crate bibliography mapped to all 300 catalogue projects.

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
- [SeaORM](https://github.com/SeaQL/sea-orm) — async ORM for Rust.
- [Tracing Docs](https://docs.rs/tracing/latest/tracing/) — structured, async-aware instrumentation and spans.
- [Tonic Docs](https://docs.rs/tonic/latest/tonic/) — gRPC over HTTP/2 in Rust.
- [Quinn Docs](https://docs.rs/quinn/latest/quinn/) — QUIC transport implementation.

## Embedded Rust & robotics

- [The Embedded Rust Book](https://docs.rust-embedded.org/book/) — `no_std`, HALs, interrupts, debugging, DMA, async on MCUs.
- [Embedded Rust Discovery Book](https://docs.rust-embedded.org/discovery/) — hands-on microcontroller course with a board.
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
- [nalgebra](https://docs.rs/nalgebra/latest/nalgebra/) — linear algebra, geometry, quaternions, fixed-size matrices (host + `no_std`).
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
- [nalgebra](https://docs.rs/nalgebra/latest/nalgebra/) — linear algebra and geometry.
- [glam](https://docs.rs/glam/latest/glam/) — fast vector/matrix math.
- [rapier](https://rapier.rs/) — physics engines for robotics/games.
- [rerun](https://rerun.io/) — robotics visualization/logging.
- [mavlink crate](https://docs.rs/mavlink/latest/mavlink/) — MAVLink protocol implementation for drones.
- [socketcan](https://docs.rs/socketcan/latest/socketcan/) — Linux CAN bus access from Rust.
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/) — ergonomic SQLite bindings for Rust.
- [redb](https://docs.rs/redb/latest/redb/) — pure-Rust embedded ACID key-value database with a B-tree engine.
- [Polars](https://pola.rs/) — fast columnar DataFrame library in Rust with lazy query planning.
- [Apache DataFusion](https://datafusion.apache.org/) — extensible Rust SQL query engine over Apache Arrow.
- [Apache Arrow for Rust](https://arrow.apache.org/rust/) — columnar in-memory format and compute kernels.
- [reqwest](https://docs.rs/reqwest/latest/reqwest/) — ergonomic async HTTP client built on Hyper/Tokio.
- [tokio-util](https://docs.rs/tokio-util/latest/tokio_util/) — async codecs, cancellation tokens, and utility combinators.
- [tower-http](https://docs.rs/tower-http/latest/tower_http/) — HTTP middleware (CORS, compression, tracing, timeouts) for Tower stacks.
- [dashmap](https://docs.rs/dashmap/latest/dashmap/) — concurrent sharded HashMap with minimal lock contention.
- [parking_lot](https://docs.rs/parking_lot/latest/parking_lot/) — fast, compact synchronization primitives (Mutex, RwLock, Condvar).
- [flume](https://docs.rs/flume/latest/flume/) — featureful multi-producer multi-consumer channels.
- [chumsky](https://docs.rs/chumsky/latest/chumsky/) — parser combinators with error recovery for Rust.
- [logos](https://docs.rs/logos/latest/logos/) — fast lexer generator that turns enums into token streams.
- [egui](https://docs.rs/egui/latest/egui/) — immediate-mode GUI in pure Rust for web, desktop, and games.
- [Bevy](https://bevyengine.org/) — ECS-driven game engine written in Rust.
- [Leptos](https://leptos.dev/) — fine-grained reactive full-stack web framework in Rust.
- [Dioxus](https://dioxuslabs.com/) — cross-platform UI (web, desktop, mobile) with a React-like model.
- [mockall](https://docs.rs/mockall/latest/mockall/) — flexible mocking library for Rust traits.
- [rstest](https://docs.rs/rstest/latest/rstest/) — fixtures and table-driven parameterized tests.
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) — source-based LLVM coverage for Rust tests.
- [Divan](https://docs.rs/divan/latest/divan/) — low-overhead benchmarking with allocation profiling.
- [iai-callgrind](https://docs.rs/iai-callgrind/latest/iai_callgrind/) — deterministic instruction/cache/branch benchmarks via Callgrind.
- [dhat](https://docs.rs/dhat/latest/dhat/) — heap profiling and allocation analysis for Rust programs.
- [Tauri](https://tauri.app/) — build lightweight desktop/mobile apps with a Rust backend and web frontend.

## Compilers, VMs & programming languages

- [Crafting Interpreters](https://craftinginterpreters.com/) — free book building a tree-walking interpreter and a bytecode VM from scratch.
- [Writing an Interpreter in Go](https://interpreterbook.com/) — build a lexer, parser, Pratt evaluator, and REPL step by step.
- [Writing a Compiler in Go](https://compilerbook.com/) — bytecode compiler and stack VM with closures, scopes, and garbage collection.
- [Let's Build a Compiler](https://compilers.iecc.com/crenshaw/) — classic Crenshaw tutorial on recursive-descent compilers and code generation.
- [LLVM Language Reference](https://llvm.org/docs/LangRef.html) — precise semantics of LLVM IR, types, instructions, and metadata.
- [LLVM Programmer's Manual](https://llvm.org/docs/ProgrammersManual.html) — core LLVM data structures, passes, and writing new passes.
- [LLVM Analysis and Transform Passes](https://llvm.org/docs/Passes.html) — catalog of built-in LLVM optimization passes.
- [Cranelift](https://cranelift.dev/) — fast, secure, low-level code generator used by Wasmtime and rustc.
- [Cranelift IR Reference](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/docs/ir.md) — instruction set, control flow, and semantics of Cranelift IR.
- [Simple but Powerful Pratt Parsing](https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html) — matklad's walkthrough of precedence climbing for expressions.
- [Types and Programming Languages](https://www.cis.upenn.edu/~bcpierce/tapl/) — Pierce's textbook on lambda calculus, type systems, and semantics.
- [Software Foundations](https://softwarefoundations.cis.upenn.edu/) — Coq-based course on logic, programming languages, and verification.
- [Hindley–Milner type system](https://en.wikipedia.org/wiki/Hindley%E2%80%93Milner_type_system) — principal type inference, unification, and let-polymorphism overview.
- [Compilers: Principles, Techniques, and Tools](https://en.wikipedia.org/wiki/Compilers:_Principles,_Techniques,_and_Tools) — overview of the "Dragon Book" compiler construction classic.
- [Language Implementation Patterns](https://pragprog.com/titles/tpdsl/language-implementation-patterns/) — parser, interpreter, and code generator patterns by Terence Parr.
- [V8's Ignition interpreter](https://v8.dev/blog/ignition-interpreter) — how V8 moved from AST interpretation to a compact bytecode VM.
- [V8's Sparkplug baseline compiler](https://v8.dev/blog/sparkplug) — a fast non-optimizing JIT for reducing interpreter overhead.
- [V8 TurboFan](https://v8.dev/docs/turbofan) — optimizing JIT compiler architecture in V8.
- [LuaJIT](https://luajit.org/) — tracing JIT for Lua and its design philosophy.
- [WebAssembly specification](https://webassembly.github.io/spec/) — formal semantics and validation rules for Wasm core.
- [WASI](https://wasi.dev/) — the WebAssembly System Interface for portable, sandboxed system APIs.
- [Wasmtime](https://docs.wasmtime.dev/) — fast Wasm/WASI runtime with Cranelift and component model support.
- [wasm-tools](https://github.com/bytecodealliance/wasm-tools) — CLI and Rust libraries to parse, validate, transform, and componentize Wasm.

## Operating systems & kernel

- [Operating Systems: Three Easy Pieces](https://pages.cs.wisc.edu/~remzi/OSTEP/) — free, canonical OS textbook on virtualization, concurrency, and persistence.
- [OSTEP Projects](https://github.com/remzi-arpacidusseau/ostep-projects) — hands-on projects accompanying OSTEP (shell, memory, file systems).
- [xv6-riscv](https://github.com/mit-pdos/xv6-riscv) — small Unix-like teaching kernel in RISC-V C with processes, paging, file system, and locks.
- [MIT 6.1810 Operating System Engineering](https://pdos.csail.mit.edu/6.1810/) — labs building on xv6 (syscalls, traps, paging, COW, networking).
- [The Linux Programming Interface](https://man7.org/tlpi/) — Kerrisk's comprehensive guide to Linux/UNIX system calls and POSIX APIs.
- [Linux man-pages](https://www.kernel.org/doc/man-pages/) — official manual pages for syscalls, library functions, and file formats.
- [Linux kernel documentation](https://docs.kernel.org/) — maintained documentation for kernel internals, locking, memory management, and APIs.
- [LWN Kernel Index](https://lwn.net/Kernel/Index/) — deeply technical Linux kernel articles and release coverage.
- [What Every Programmer Should Know About Memory](https://people.freebsd.org/~lstewart/articles/cpumemory.pdf) — Ulrich Drepper's classic on caches, memory barriers, and NUMA.
- [Computer Systems: A Programmer's Perspective](https://csapp.cs.cmu.edu/) — data representation, assembly, memory hierarchy, linking, concurrency, and performance.
- [Writing an OS in Rust](https://os.phil-opp.com/) — step-by-step bare-metal Rust kernel: bootloader, interrupts, paging, allocator, async.
- [OSDev Wiki](https://wiki.osdev.org/) — community reference for bootloaders, x86/ARM internals, drivers, and kernel development.
- [Redox OS](https://www.redox-os.org/) — Unix-like microkernel operating system written in Rust.
- [Theseus OS](https://theseus-os.github.io/Theseus/) — intralingual Rust OS exploring live evolution and ownership-based state.
- [Rust for Linux](https://github.com/Rust-for-Linux/linux) — Rust abstractions and drivers in the Linux kernel tree.
- [Linux Insides](https://0xax.gitbooks.io/linux-insides/content/) — book on Linux kernel internals, boot, interrupts, and syscalls.
- [eBPF Documentation](https://docs.ebpf.io/) — official docs for eBPF programs, verifier, maps, and attach points.
- [bpftrace](https://bpftrace.org/) — high-level tracing language for eBPF with one-liners and scripts.
- [Aya](https://aya-rs.dev/) — pure-Rust eBPF library and tooling for writing and loading kernel programs.
- [Linux Kernel Module Programming Guide](https://sysprog21.github.io/lkmpg/) — modern guide to kernel modules, device drivers, and concurrency.
- [liburing / io_uring](https://github.com/axboe/liburing) — userspace library and examples for Linux's io_uring async I/O interface.
- [namespaces(7)](https://man7.org/linux/man-pages/man7/namespaces.7.html) — Linux namespaces (PID, mount, network, user, cgroup) reference.
- [cgroups(7)](https://man7.org/linux/man-pages/man7/cgroups.7.html) — Linux control groups v1/v2 resource accounting and limits.
- [Firecracker microVM](https://firecracker-microvm.github.io/) — lightweight KVM-based microVMs used for serverless and container isolation.

## Distributed systems & databases

- [Designing Data-Intensive Applications](https://dataintensive.net/) — Kleppmann's guide to replication, partitioning, transactions, and distributed systems.
- [Distributed Systems (3rd edition, free)](https://www.distributed-systems.net/index.php/books/ds3/) — van Steen & Tanenbaum's comprehensive distributed systems textbook.
- [Distributed Systems for Fun and Profit](https://book.mixu.net/distsys/) — concise free introduction to distributed systems theory and practice.
- [Raft Consensus Algorithm](https://raft.github.io/) — the Raft paper, visualization, talks, and implementations.
- [The Secret Lives of Data: Raft](https://thesecretlivesofdata.com/raft/) — interactive visual walkthrough of Raft leader election and log replication.
- [Paxos Made Simple](https://lamport.azurewebsites.net/pubs/paxos-simple.pdf) — Lamport's concise Paxos description.
- [Time, Clocks, and the Ordering of Events](https://lamport.azurewebsites.net/pubs/time-clocks.pdf) — Lamport's foundational paper on logical clocks and causal ordering.
- [MIT 6.824 / 6.5840 Distributed Systems](https://pdos.csail.mit.edu/6.824/) — famous course and labs implementing Raft, KV stores, and sharding.
- [Jepsen](https://jepsen.io/) — analyses of distributed databases under partitions and faults.
- [CRDTs](https://crdt.tech/) — resources, papers, and implementations for conflict-free replicated data types.
- [Spanner: Google's Globally-Distributed Database](https://research.google/pubs/pub39966/) — TrueTime, external consistency, and globally distributed transactions.
- [Amazon Dynamo paper](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — consistent hashing, quorums, vector clocks, and leaderless replication.
- [CAP theorem](https://en.wikipedia.org/wiki/CAP_theorem) — consistency, availability, partition tolerance trade-off overview.
- [PACELC theorem](https://en.wikipedia.org/wiki/PACELC_theorem) — latency/consistency extension to CAP.
- [TLA+](https://lamport.azurewebsites.net/tla/tla.html) — specification language for concurrent and distributed systems.
- [TLA+ Video Course](https://lamport.azurewebsites.net/video/videos.html) — Leslie Lamport's course on specifying and model-checking systems.
- [TigerBeetle](https://github.com/tigerbeetle/tigerbeetle) — financial accounting database built with deterministic simulation testing.
- [FoundationDB](https://github.com/apple/foundationdb) — distributed transactional key-value store with deterministic simulation testing.
- [turmoil](https://github.com/tokio-rs/turmoil) — deterministic simulation testing for Tokio services (network partitions, delays, simulation time).
- [Stateright](https://github.com/stateright/stateright) — model checker and explorer for Rust distributed protocols.
- [raft-rs](https://github.com/tikv/raft-rs) — TiKV's production Raft implementation in Rust.
- [OpenRaft](https://github.com/databendlabs/openraft) — advanced Raft consensus crate for async Rust applications.
- [Amazon Builders' Library](https://aws.amazon.com/builders-library/) — practical articles on distributed systems design, retries, timeouts, and operations.
- [Database Internals](https://www.databass.dev/) — Alex Petrov's deep dive into storage engines, B-trees, LSM trees, and distributed databases.
- [MIT 6.830 Database Systems](https://ocw.mit.edu/courses/6-830-database-systems-fall-2010/) — database internals course with labs on query optimization and transactions.
- [Use The Index, Luke](https://use-the-index-luke.com/) — SQL indexing and query performance guide.
- [SQLite Architecture](https://www.sqlite.org/arch.html) — overview of SQLite's parser, code generator, B-tree, pager, and VDBE.
- [SQLite Query Planner](https://www.sqlite.org/optoverview.html) — how SQLite chooses indexes and join orders.
- [PostgreSQL Internals](https://www.postgresql.org/docs/current/internals.html) — bundled docs on Postgres architecture, storage, and planner.
- [PostgreSQL MVCC](https://www.postgresql.org/docs/current/mvcc.html) — MVCC, isolation levels, and vacuum behavior in Postgres.
- [PostgreSQL Using EXPLAIN](https://www.postgresql.org/docs/current/using-explain.html) — how to read query plans and actual execution metrics.
- [Let's Build a Simple Database](https://cstack.github.io/db_tutorial/) — build a SQLite-like database in C step by step.
- [RocksDB Wiki](https://github.com/facebook/rocksdb/wiki) — LSM-tree storage engine internals, compaction, and tuning.
- [DuckDB Documentation](https://duckdb.org/docs/) — in-process analytical SQL database with columnar vectorized execution.
- [Apache Arrow](https://arrow.apache.org/docs/) — columnar in-memory format and interoperable ecosystem.
- [Apache Parquet](https://parquet.apache.org/docs/) — columnar file format for analytics with compression and predicate pushdown.
- [redb](https://github.com/cberner/redb) — pure-Rust embedded ACID B-tree database.
- [sled](https://github.com/spacejam/sled) — experimental embedded Rust key-value store.
- [Apache Iceberg](https://iceberg.apache.org/) — open table format for huge analytic tables with schema evolution and time travel.

## Networking, protocols & the web

- [Beej's Guide to Network Programming](https://beej.us/guide/bgnet/) — practical socket programming guide with examples.
- [Computer Networking: A Top-Down Approach](https://gaia.cs.umass.edu/kurose_ross/index.php) — Kurose & Ross textbook resources and interactive problems.
- [Computer Networks: A Systems Approach](https://book.systemsapproach.org/) — free textbook on network architecture, routing, congestion, and applications.
- [High Performance Browser Networking](https://hpbn.co/) — free book on HTTP, WebRTC, WebSocket, TLS, and browser networking performance.
- [RFC 9110 HTTP Semantics](https://datatracker.ietf.org/doc/html/rfc9110) — HTTP methods, status codes, headers, and semantics.
- [RFC 9113 HTTP/2](https://datatracker.ietf.org/doc/html/rfc9113) — HTTP/2 framing, streams, flow control, HPACK, and server push.
- [RFC 9114 HTTP/3](https://datatracker.ietf.org/doc/html/rfc9114) — HTTP/3 mapping over QUIC.
- [RFC 9000 QUIC](https://datatracker.ietf.org/doc/html/rfc9000) — QUIC transport: streams, packet numbers, frames, and connection migration.
- [RFC 9002 QUIC Loss Detection and Congestion Control](https://datatracker.ietf.org/doc/html/rfc9002) — recovery, PTO, and congestion control for QUIC.
- [RFC 9293 TCP](https://datatracker.ietf.org/doc/html/rfc9293) — consolidated TCP specification.
- [RFC 791 IPv4](https://datatracker.ietf.org/doc/html/rfc791) — original IPv4 packet format and addressing.
- [RFC 1035 DNS](https://datatracker.ietf.org/doc/html/rfc1035) — DNS wire format, compression pointers, and resource records.
- [RFC 7541 HPACK](https://datatracker.ietf.org/doc/html/rfc7541) — header compression for HTTP/2.
- [RFC 6455 WebSocket](https://datatracker.ietf.org/doc/html/rfc6455) — The WebSocket Protocol.
- [RFC 6265 HTTP State Management (Cookies)](https://datatracker.ietf.org/doc/html/rfc6265) — cookie semantics and security considerations.
- [The Illustrated TLS 1.3 Connection](https://tls13.xargs.org/) — byte-by-byte annotated TLS 1.3 handshake.
- [Julia Evans: Networking! zine](https://wizardzines.com/zines/networking/) — illustrated zine on packets, TCP, DNS, TLS, and networking tools.
- [Wireshark User's Guide](https://www.wireshark.org/docs/wsug_html_chunked/) — packet capture and protocol analysis guide.
- [Cloudflare Learning Center](https://www.cloudflare.com/learning/) — accessible explainers on DNS, DDoS, TLS, CDNs, and network security.
- [BBR: Congestion-Based Congestion Control](https://queue.acm.org/detail.cfm?id=3022184) — the BBR paper from ACM Queue.
- [smoltcp](https://github.com/smoltcp-rs/smoltcp) — standalone, event-driven TCP/IP stack in Rust for embedded and bare-metal.
- [quinn](https://github.com/quinn-rs/quinn) — async QUIC implementation in Rust built on rustls and Tokio.
- [h2](https://github.com/hyperium/h2) — HTTP/2 client/server implementation powering Hyper.
- [rustls](https://github.com/rustls/rustls) — modern memory-safe TLS implementation in Rust.
- [mio](https://github.com/tokio-rs/mio) — lightweight non-blocking I/O layer powering Tokio.
- [Everything curl](https://everything.curl.dev/) — free book about curl, HTTP, and networking from the command line.
- [MDN Web Docs: HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP) — practical reference for HTTP headers, caching, CORS, and cookies.

## GPU, graphics & WebAssembly

- [CUDA C++ Best Practices Guide](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/) — performance optimization guidance for CUDA kernels.
- [PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/) — NVIDIA's virtual instruction set architecture reference.
- [GPU Gems](https://developer.nvidia.com/gpugems/gpugems) — free classic volumes on GPU programming techniques.
- [GPU MODE lectures](https://github.com/gpu-mode/lectures) — community lecture series on CUDA, Triton, and GPU performance.
- [Triton](https://triton-lang.org/) — Python-like DSL that compiles GPU kernels to PTX/cubin.
- [CUTLASS](https://github.com/NVIDIA/cutlass) — header-only CUDA templates for GEMM, convolutions, and warp-specialized kernels.
- [NVIDIA Nsight Compute](https://developer.nvidia.com/nsight-compute) — kernel profiler for GPU performance counters and roofline analysis.
- [NVIDIA Nsight Systems](https://developer.nvidia.com/nsight-systems) — system-wide timeline profiler for CPU/GPU workloads.
- [WebGPU Specification](https://www.w3.org/TR/webgpu/) — W3C API for GPU compute and rendering on the web.
- [WGSL Specification](https://www.w3.org/TR/WGSL/) — WebGPU Shading Language semantics and syntax.
- [Learn wgpu](https://sotrh.github.io/learn-wgpu/) — step-by-step Rust wgpu tutorial from window to 3D.
- [wgpu documentation](https://docs.rs/wgpu/latest/wgpu/) — Rust GPU API docs for Vulkan/Metal/DX12/WebGPU backends.
- [WebGL Fundamentals](https://webglfundamentals.org/) — clear tutorials on WebGL and 3D graphics fundamentals.
- [WebGPU Fundamentals](https://webgpufundamentals.org/) — modern GPU programming tutorials using WebGPU.
- [Vulkan Tutorial](https://vulkan-tutorial.com/) — explicit graphics API tutorial covering pipelines, command buffers, and sync.
- [The Book of Shaders](https://thebookofshaders.com/) — gentle interactive guide to fragment shaders and procedural graphics.
- [Ray Tracing in One Weekend](https://raytracing.github.io/) — free series building a ray tracer from scratch.
- [Rust and WebAssembly book](https://rustwasm.github.io/docs/book/) — compiling Rust to Wasm, wasm-bindgen, and web integration.
- [wasm-bindgen Guide](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/) — JS/Rust bindings, types, and tooling for WebAssembly.
- [Emscripten Documentation](https://emscripten.org/docs/) — toolchain for compiling C/C++ to WebAssembly.
- [Khronos Vulkan Guide](https://docs.vulkan.org/guide/latest/) — official Vulkan guide covering modern best practices and synchronization.

## AI, ML & LLM engineering

- [Attention Is All You Need](https://arxiv.org/abs/1706.03762) — the transformer paper introducing self-attention and multi-head attention.
- [The Illustrated Transformer](https://jalammar.github.io/illustrated-transformer/) — visual explanation of transformer blocks, attention, and decoding.
- [The Annotated Transformer](https://nlp.seas.harvard.edu/annotated-transformer/) — line-by-line PyTorch implementation of the transformer.
- [Neural Networks: Zero to Hero](https://karpathy.ai/zero-to-hero.html) — Karpathy's course building autograd, language models, and GPT step by step.
- [Deep Learning](https://www.deeplearningbook.org/) — Goodfellow, Bengio, and Courville's foundational textbook.
- [Dive into Deep Learning](https://d2l.ai/) — interactive textbook with code for deep learning foundations and transformers.
- [Hugging Face NLP Course](https://huggingface.co/learn/nlp-course) — practical transformers, datasets, tokenizers, and fine-tuning tutorials.
- [Hugging Face Transformers Docs](https://huggingface.co/docs/transformers) — library docs for transformer models and training/inference APIs.
- [Hugging Face TRL](https://huggingface.co/docs/trl) — reinforcement learning from human feedback, DPO, GRPO, and reward modeling.
- [Hugging Face PEFT](https://huggingface.co/docs/peft) — parameter-efficient fine-tuning including LoRA and adapters.
- [LLM Visualization](https://bbycroft.net/llm) — interactive 3D visualization of a GPT-style model forward pass.
- [LoRA: Low-Rank Adaptation](https://arxiv.org/abs/2106.09685) — low-rank adapters for parameter-efficient fine-tuning.
- [QLoRA](https://arxiv.org/abs/2305.14314) — quantized backpropagation into frozen 4-bit models with LoRA.
- [FlashAttention](https://arxiv.org/abs/2205.14135) — IO-aware exact attention kernel using tiling and online softmax.
- [Language Models are Few-Shot Learners](https://arxiv.org/abs/2005.14165) — the GPT-3 paper on scaling and in-context learning.
- [InstructGPT](https://arxiv.org/abs/2203.02155) — training language models to follow instructions with human feedback (RLHF).
- [Direct Preference Optimization](https://arxiv.org/abs/2305.18290) — DPO replaces RLHF's reward model with a classification loss.
- [DeepSeek-V2](https://arxiv.org/abs/2405.04434) — Multi-head Latent Attention and DeepSeekMoE architecture.
- [DeepSeek-V3](https://arxiv.org/abs/2412.19437) — efficient MoE training, FP8, MTP, and auxiliary-loss-free balancing.
- [DeepSeek-R1](https://arxiv.org/abs/2501.12948) — reasoning models trained with large-scale reinforcement learning (GRPO).
- [Mamba](https://arxiv.org/abs/2312.00752) — selective state space models as linear-time sequence models.
- [Scaling Laws for Neural Language Models](https://arxiv.org/abs/2001.08361) — empirical scaling of loss with parameters, data, and compute.
- [Chain-of-Thought Prompting](https://arxiv.org/abs/2201.11903) — eliciting multi-step reasoning in large language models.
- [ReAct](https://arxiv.org/abs/2210.03629) — interleaving reasoning traces and tool actions for language agents.
- [Denoising Diffusion Probabilistic Models](https://arxiv.org/abs/2006.11239) — diffusion models for image generation.
- [The Illustrated Stable Diffusion](https://jalammar.github.io/illustrated-stable-diffusion/) — visual overview of diffusion, U-Net, VAE, and text conditioning.
- [The Annotated Diffusion Model](https://huggingface.co/blog/annotated-diffusion) — step-by-step implementation of DDPM in PyTorch.
- [Lil'Log](https://lilianweng.github.io/) — deeply researched posts on LLMs, diffusion, agents, and RL.
- [vLLM Docs](https://docs.vllm.ai/) — high-throughput LLM serving with PagedAttention.
- [llama.cpp](https://github.com/ggml-org/llama.cpp) — C/C++ LLM inference with GGUF quantization across CPUs and GPUs.
- [Candle](https://github.com/huggingface/candle) — minimalist Rust ML framework with transformer and LLM examples.
- [Burn](https://burn.dev/) — comprehensive Rust deep learning framework with backends and training loops.
- [tch-rs](https://github.com/LaurentMazare/tch-rs) — Rust bindings to PyTorch's libtorch.
- [Hugging Face Tokenizers](https://github.com/huggingface/tokenizers) — fast BPE/Unigram/WordPiece tokenizers in Rust.
- [nanoGPT](https://github.com/karpathy/nanoGPT) — minimal GPT training/fine-tuning codebase.
- [micrograd](https://github.com/karpathy/micrograd) — tiny autograd engine and neural network library in ~150 lines.
- [Practical Deep Learning for Coders](https://course.fast.ai/) — top-down practical deep learning course.
- [Reinforcement Learning: An Introduction](http://incompleteideas.net/book/the-book-2nd.html) — Sutton & Barto's free RL textbook.
- [Spinning Up in Deep RL](https://spinningup.openai.com/) — educational resource on deep reinforcement learning algorithms.

## Security, cryptography & verification

- [Real-World Cryptography](https://www.manning.com/books/real-world-cryptography) — Wong's guide to applied crypto across TLS, signatures, and messaging.
- [Cryptography I (Coursera)](https://www.coursera.org/learn/crypto) — Dan Boneh's cryptography course covering primitives and attacks.
- [Cryptopals Challenges](https://cryptopals.com/) — practical cryptanalysis exercises from ECB to nonce reuse.
- [Cryptographic Right Answers](https://latacora.micro.blog/2018/04/03/cryptographic-right-answers.html) — Latacora's pragmatic defaults for which crypto primitives to use.
- [RFC 8446 TLS 1.3](https://datatracker.ietf.org/doc/html/rfc8446) — TLS 1.3 protocol specification and security properties.
- [RFC 9180 HPKE](https://datatracker.ietf.org/doc/html/rfc9180) — Hybrid Public Key Encryption standard.
- [RFC 6962 Certificate Transparency](https://datatracker.ietf.org/doc/html/rfc6962) — append-only transparency logs for TLS certificates.
- [RFC 8725 JWT Best Current Practices](https://datatracker.ietf.org/doc/html/rfc8725) — common JWT pitfalls and security recommendations.
- [OAuth 2.0 Security Best Current Practice](https://datatracker.ietf.org/doc/html/draft-ietf-oauth-security-topics) — current guidance for OAuth/OIDC security.
- [Noise Protocol Framework](https://noiseprotocol.org/noise.html) — composable handshake patterns for secure protocols.
- [OWASP Top 10](https://owasp.org/www-project-top-ten/) — most critical web application security risks.
- [OWASP Cheat Sheet Series](https://cheatsheetseries.owasp.org/) — practical implementation guides for auth, sessions, injection, and more.
- [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) — Application Security Verification Standard requirements.
- [CWE Top 25](https://cwe.mitre.org/top25/) — most dangerous software weaknesses.
- [NIST FIPS Publications](https://csrc.nist.gov/publications/fips) — official cryptographic standards (AES, SHA, ML-KEM, ML-DSA, SLH-DSA).
- [NIST Post-Quantum Cryptography](https://csrc.nist.gov/projects/post-quantum-cryptography) — PQC standardization project, algorithms, and migration guidance.
- [FIPS 203 ML-KEM](https://csrc.nist.gov/pubs/fips/203/final) — module-lattice-based key encapsulation mechanism standard.
- [FIPS 204 ML-DSA](https://csrc.nist.gov/pubs/fips/204/final) — module-lattice-based digital signature standard.
- [RustCrypto](https://github.com/RustCrypto) — pure-Rust cryptographic algorithm and protocol crates.
- [ring](https://github.com/briansmith/ring) — high-assurance crypto primitives in Rust/C/assembly used by rustls.
- [rustls](https://rustls.dev/) — memory-safe TLS library in Rust.
- [libcrux](https://github.com/cryspen/libcrux) — formally verified cryptographic implementations in Rust.
- [Passkeys](https://passkeys.dev/) — WebAuthn/passkey developer resources for phishing-resistant sign-in.
- [Verus](https://github.com/verus-lang/verus) — SMT-based verifier for Rust with specifications and proofs.
- [Creusot](https://github.com/creusot-rs/creusot) — deductive verification for Rust via Why3.
- [Prusti](https://github.com/viperproject/prusti-dev) — Viper-based deductive verifier for Rust programs.
- [HACL* / Project Everest](https://hacl-star.github.io/) — formally verified cryptographic library in F*.
- [subtle](https://docs.rs/subtle/latest/subtle/) — constant-time comparison and selection traits for Rust (used with Kani for proofs).
- [zeroize](https://docs.rs/zeroize/latest/zeroize/) — securely zero memory on drop for secrets.
- [secrecy](https://docs.rs/secrecy/latest/secrecy/) — secret wrappers that avoid accidental logging/debugging.

## Math, CS theory & practice

- [Mathematics for Machine Learning](https://mml-book.github.io/) — free book covering linear algebra, calculus, probability, and optimization for ML.
- [Essence of Linear Algebra](https://www.3blue1brown.com/topics/linear-algebra) — 3Blue1Brown's visual linear algebra series.
- [3Blue1Brown](https://www.3blue1brown.com/) — visual explanations of math, neural networks, and linear algebra.
- [MIT 6.042J Mathematics for Computer Science](https://ocw.mit.edu/courses/6-042j-mathematics-for-computer-science-spring-2015/) — proofs, probability, number theory, and discrete math.
- [Algorithms (Jeff Erickson)](https://jeffe.cs.illinois.edu/teaching/algorithms/) — free comprehensive algorithms textbook with clear intuition.
- [Introduction to Algorithms (CLRS)](https://mitpress.mit.edu/9780262046305/introduction-to-algorithms/) — the standard algorithms reference textbook.
- [CSES Problem Set](https://cses.fi/problemset/) — structured competitive programming problem set covering core algorithms.
- [Project Euler](https://projecteuler.net/) — math-flavored programming problems.
- [Information Theory, Inference, and Learning Algorithms](https://www.inference.org.uk/itila/book.html) — MacKay's free book on information theory and ML.
- [Linear Algebra Done Right](https://linear.axler.net/) — Axler's free linear algebra textbook focused on vector spaces and operators.
- [Immersive Linear Algebra](https://immersivemath.com/ila/) — interactive visual linear algebra book.
- [Probabilistic Machine Learning](https://probml.github.io/pml-book/) — Murphy's free modern ML textbooks.
- [Category Theory for Programmers](https://github.com/hmemcpy/milewski-ctfp-pdf) — Milewski's book linking category theory and Haskell/Rust-style FP.
- [Teach Yourself Computer Science](https://teachyourselfcs.com/) — curated self-study curriculum for CS fundamentals.
- [Open Source Society University: Computer Science](https://github.com/ossu/computer-science) — community curriculum with courses and order of study.
- [CS50: Introduction to Computer Science](https://cs50.harvard.edu/x/) — Harvard's entry-level CS course with C, algorithms, and Python.

## Community & learning

- [Rust Users Forum](https://users.rust-lang.org/) — friendly Q&A and design discussions.
- [Rust Internals Forum](https://internals.rust-lang.org/) — language/library design discussions.
- [Rust Subreddit](https://www.reddit.com/r/rust/) — news, releases, project showcases.
- [This Week in Rust](https://this-week-in-rust.org/) — weekly newsletter of releases, crates, articles, jobs.
- [Rust Blog](https://blog.rust-lang.org/) — official release announcements and roadmap updates.
- [Rust Foundation](https://foundation.rust-lang.org/) — governance, funding, and community initiatives.
- [Shuttle / Rust Cheatsheets](https://cheats.rs/) — Rust language cheat sheet (syntax, types, traits, ecosystem).
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust) — giant curated list of crates, tools, and resources.
- [Awesome Ratatui](https://github.com/ratatui/awesome-ratatui) — TUI apps, widgets, and tutorials.
- [Rustacean Station Podcast](https://rustacean-station.org/) — interviews with Rust maintainers and teams.
- [Jon Gjengset YouTube](https://www.youtube.com/c/JonGjengset) — deep Rust streams/courses (ownership, async, atomics, performance).
- [Rust Exercises](https://rust-exercises.com/) — 100 exercises from basics to advanced Rust.

## Finance, Quant & Economics

- [QuantLib documentation](https://www.quantlib.org/) — Open-source quantitative finance library reference for pricing, curves, and calibration.
- [BIS Basel Framework — FRTB market risk](https://www.bis.org/bcbs/publ/d424.htm) — Basel Committee standards for market-risk capital and model risk governance.
- [Rust `rust_decimal` documentation](https://docs.rs/rust_decimal/latest/rust_decimal/) — Fixed-precision decimal arithmetic for prices, accounting, and financial calculations.
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/) — Dense linear algebra for portfolio optimization, factor models, and analytics.
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/) — N-dimensional arrays for returns matrices, risk factors, and scenario grids.

## Physics, Simulation & Scientific Computing

- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/) — Matrices, vectors, and transformations for mechanics and simulation.
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/) — Multi-dimensional arrays for PDE grids, fields, and Monte Carlo batches.
- [Cambridge: Quantum Computation and Quantum Information](https://www.cambridge.org/core/books/quantum-computation-and-quantum-information/01E10196D0A682A6AEFFEA52D53BE9AE) — Nielsen & Chuang reference on quantum circuits and statevector concepts.
- [SciPy documentation](https://docs.scipy.org/doc/scipy/) — Reference algorithms and conventions for numerical integration, FFT, optimization, and scientific computing.
- [Rust `rustfft` documentation](https://docs.rs/rustfft/latest/rustfft/) — High-performance FFT crate for spectral methods, audio, and signals.

## Mathematics & Numerical Methods

- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/) — Dense matrices, decompositions, and linear-algebra abstractions.
- [Rust `num` crate documentation](https://docs.rs/num/latest/num/) — Numeric traits, complex numbers, big integers, and rationals.
- [Robust geometric predicates (Shewchuk)](https://www.cs.cmu.edu/~quake/robust.html) — Adaptive precision orientation/incircle predicates for computational geometry.
- [Kani Rust Verifier](https://model-checking.github.io/kani/) — Bounded model checking for Rust code, useful for arithmetic and unsafe kernels.
- [Rust `num-bigint` documentation](https://docs.rs/num-bigint/latest/num_bigint/) — Arbitrary-precision integer arithmetic for exact number theory.
- [Rust `num-rational` documentation](https://docs.rs/num-rational/latest/num_rational/) — Exact rational numbers and arithmetic.
- [Rust `rustfft` documentation](https://docs.rs/rustfft/latest/rustfft/) — FFT implementations for spectral algorithms and convolutions.

## Bioinformatics, Genomics & Computational Biology

- [Rust `bio` (rust-bio) documentation](https://docs.rs/bio/latest/bio/) — K-mers, suffix arrays/FM-index, alignment, and bioinformatics I/O.
- [Rust `noodles` documentation](https://docs.rs/noodles/latest/noodles/) — Modular SAM/BAM/CRAM/VCF/BED/GFF/FASTQ parsers and writers.
- [SAM/BAM specification](https://samtools.github.io/hts-specs/SAMv1.pdf) — Sequence Alignment/Map format specification for aligned reads.
- [VCF specification 4.2](https://samtools.github.io/hts-specs/VCFv4.2.pdf) — Variant Call Format specification for genomic variants.
- [HTSlib documentation](https://www.htslib.org/doc/) — Reference library documentation for BAM/CRAM/VCF tooling.
- [Biopython tutorial and cookbook](https://biopython.org/DIST/docs/tutorial/Tutorial.html) — Accessible reference for sequence formats, alignment, and phylogenetics concepts.
- [NCBI BLAST documentation](https://blast.ncbi.nlm.nih.gov/doc/blast-help/) — Sequence similarity search and alignment documentation.

## Cloud, DevOps, SRE & Platform Engineering

- [Kubernetes architecture documentation](https://kubernetes.io/docs/concepts/architecture/) — Control plane, nodes, reconciliation, and core object model.
- [OpenTelemetry documentation](https://opentelemetry.io/docs/) — Vendor-neutral traces, metrics, logs, and context propagation.
- [Google SRE Books](https://sre.google/books/) — SLOs, error budgets, incident response, and reliability engineering practices.
- [Rust `kube` documentation](https://docs.rs/kube/latest/kube/) — Kubernetes API client and controller/operator ecosystem in Rust.
- [Rust `opentelemetry` documentation](https://docs.rs/opentelemetry/latest/opentelemetry/) — Rust OpenTelemetry SDK/API instrumentation.
- [SLSA supply-chain security framework](https://slsa.dev/) — Provenance, build hardening, and supply-chain integrity levels.
- [CNCF Cloud Native Landscape](https://landscape.cncf.io/) — Map of cloud-native projects, runtimes, and observability tooling.

## Data Engineering, Analytics & Lakehouse Systems

- [Apache Arrow columnar format specification](https://arrow.apache.org/docs/format/Columnar.html) — In-memory columnar layout, validity bitmaps, and IPC model.
- [Apache Parquet documentation](https://parquet.apache.org/docs/) — Columnar file format, encodings, statistics, and predicate pushdown.
- [Apache DataFusion documentation](https://datafusion.apache.org/) — Rust SQL query planner/executor built on Arrow.
- [Rust `arrow` documentation](https://docs.rs/arrow/latest/arrow/) — Rust implementation of Arrow arrays, compute kernels, and IPC/Parquet.
- [Rust `datafusion` documentation](https://docs.rs/datafusion/latest/datafusion/) — Rust DataFusion SQL/DataFrame API and execution engine.
- [Delta Lake documentation](https://docs.delta.io/) — Lakehouse table format with ACID transactions, time travel, and schema evolution.
- [Flink documentation — event time and watermarks](https://nightlies.apache.org/flink/flink-docs-stable/docs/concepts/time/) — Streaming semantics for event-time windows and late data.

## Graphics, Games, Audio & Creative Coding

- [WebGPU specification](https://www.w3.org/TR/webgpu/) — Modern GPU API standard underlying wgpu and browser rendering.
- [Rust `wgpu` documentation](https://docs.rs/wgpu/latest/wgpu/) — Cross-platform Rust GPU abstraction for rendering and compute.
- [Rust `bevy` documentation](https://docs.rs/bevy/latest/bevy/) — ECS game engine with rendering, audio, and input ecosystems.
- [Rust `rapier3d` documentation](https://docs.rs/rapier3d/latest/rapier3d/) — Rigid-body physics and collision detection in Rust.
- [Rust `cpal` documentation](https://docs.rs/cpal/latest/cpal/) — Cross-platform audio device I/O for real-time DSP.
- [Rust `dioxus` documentation](https://docs.rs/dioxus/latest/dioxus/) — Cross-platform UI framework for web/desktop/mobile in Rust.

## Hardware, EDA & Chip Design

- [Verilator documentation](https://verilator.org/guide/latest/) — Fast SystemVerilog/Verilog simulation and linting.
- [Yosys documentation](https://yosyshq.readthedocs.io/) — Open-source RTL synthesis framework.
- [OpenROAD documentation](https://openroad.readthedocs.io/) — Open-source RTL-to-GDSII ASIC physical design flow.
- [RISC-V specifications](https://riscv.org/technical/specifications/) — Official RISC-V ISA and privilege architecture specifications.
- [Veryl hardware description language](https://github.com/veryl-lang/veryl) — Modern Rust-inspired HDL that generates SystemVerilog.
- [Spade HDL documentation](https://spade-lang.org/) — Hardware description language focused on correctness and tooling.
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/) — Embedded Rust fundamentals, PACs, HALs, and firmware patterns.
- [Ibex RISC-V core documentation](https://ibex-core.readthedocs.io/) — Open-source 32-bit RISC-V core and verification documentation.

## Aerospace, Automotive, Robotics & Control

- [ROS 2 documentation](https://docs.ros.org/en/rolling/) — Robotics middleware architecture, DDS communication, and tooling.
- [PX4 Autopilot documentation](https://docs.px4.io/main/en/) — Open-source flight controller architecture, estimation, and control.
- [MAVLink developer guide](https://mavlink.io/en/) — Lightweight UAV/drone telemetry and command protocol.
- [Ferrocene safety-qualified Rust](https://ferrocene.dev/) — Qualified Rust toolchain for safety-critical standards.
- [RTIC documentation](https://rtic.rs/) — Real-time interrupt-driven concurrency framework for embedded Rust.
- [Embassy documentation](https://embassy.dev/) — Async embedded Rust framework and ecosystem.
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/) — Linear algebra for state estimation, kinematics, and control.

## Energy, Climate & Geospatial Computing

- [Rust `geo` documentation](https://docs.rs/geo/latest/geo/) — Geometry types, algorithms, projections, and GeoJSON in Rust.
- [Rust `h3o` documentation](https://docs.rs/h3o/latest/h3o/) — H3 hexagonal hierarchical spatial indexing for Rust.
- [GDAL documentation](https://gdal.org/en/stable/) — Raster/vector geospatial data translation and processing.
- [PROJ documentation](https://proj.org/en/stable/) — Coordinate reference system transformations and geodesic calculations.
- [Copernicus Climate Data Store](https://cds.climate.copernicus.eu/) — Climate reanalysis, projections, and observational datasets.
- [Rust `rstar` documentation](https://docs.rs/rstar/latest/rstar/) — R-tree and nearest-neighbor spatial indexes in Rust.

## Healthcare, Medical Informatics & Biosignals

- [HL7 FHIR R4 specification](https://hl7.org/fhir/R4/) — Resource model, REST API, and profiles for clinical interoperability.
- [DICOM standard](https://www.dicomstandard.org/) — Medical imaging data format and communication standard.
- [dicom-rs project](https://github.com/Enet4/dicom-rs) — Rust DICOM object, dictionary, and pixel-data crates.
- [HL7 v2 product brief](https://www.hl7.org/implement/standards/product_brief.cfm?product_id=185) — Overview of HL7 v2 messaging used across hospital interfaces.
- [WHO digital health guidelines](https://www.who.int/publications/i/item/9789240020924) — Guidance on digital health interventions, governance, and equity.

## Education, Accessibility, HCI & i18n

- [WCAG 2.2](https://www.w3.org/TR/WCAG22/) — Web Content Accessibility Guidelines success criteria and conformance.
- [WAI-ARIA Authoring Practices Guide](https://www.w3.org/WAI/ARIA/apg/) — Accessible widget patterns, roles, and keyboard interactions.
- [AccessKit](https://accesskit.dev/) — Cross-platform accessibility tree infrastructure for Rust UIs.
- [Project Fluent](https://projectfluent.org/) — Localization message syntax with plural/select constructs.
- [Unicode ICU documentation](https://unicode-org.github.io/icu/) — Locale data, formatting, collation, and plural rules.
- [Rust `dioxus` documentation](https://docs.rs/dioxus/latest/dioxus/) — Cross-platform UI framework for Rust/WASM applications.
- [Rust `ratatui` documentation](https://docs.rs/ratatui/latest/ratatui/) — Terminal UI library used by interactive learning tools.
- [Nielsen usability heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/) — Foundational interaction-design heuristics for evaluation.

## Computer Architecture & Performance Engineering

- [Performance Analysis and Tuning on Modern CPUs](https://easyperf.net/) — Practical guide to CPU profiling, hardware counters, and performance analysis.
- [LLVM Language Reference](https://llvm.org/docs/LangRef.html) — IR semantics underlying Rust/LLVM code generation and optimization.
- [Rust `criterion` documentation](https://docs.rs/criterion/latest/criterion/) — Statistical benchmarking and regression detection for Rust.
- [Linux perf wiki](https://perfwiki.github.io/main/) — Documentation for `perf` profiling and hardware performance counters.
- [What Every Programmer Should Know About Memory](https://people.freebsd.org/~lstewart/articles/cpumemory.pdf) — Classic treatment of caches, memory hierarchies, and performance.

## Post-Quantum Cryptography & Advanced Crypto

- [NIST Post-Quantum Cryptography project](https://csrc.nist.gov/projects/post-quantum-cryptography) — Standardization process, submissions, and migration guidance.
- [NIST FIPS 203 — ML-KEM](https://csrc.nist.gov/pubs/fips/203/final) — Module-lattice key encapsulation standard.
- [NIST FIPS 204 — ML-DSA](https://csrc.nist.gov/pubs/fips/204/final) — Module-lattice digital signature standard.
- [NIST FIPS 205 — SLH-DSA](https://csrc.nist.gov/pubs/fips/205/final) — Stateless hash-based digital signature standard.
- [PQ-Crystals Kyber and Dilithium](https://pq-crystals.org/) — Reference designs and specifications for ML-KEM/ML-DSA families.
- [Rust `subtle` documentation](https://docs.rs/subtle/latest/subtle/) — Constant-time comparison and choice primitives.
- [Rust `zeroize` documentation](https://docs.rs/zeroize/latest/zeroize/) — Secure zeroization of secret memory.
- [Rust `pqcrypto` documentation](https://docs.rs/pqcrypto/latest/pqcrypto/) — Rust bindings to post-quantum reference implementations (audit maturity before production).

## Formal Methods & Programming Language Theory

- [Kani Rust Verifier documentation](https://model-checking.github.io/kani/) — Bounded model checking for Rust/MIR.
- [Verus guide](https://verus-lang.github.io/verus/guide/) — SMT-backed specification and verification language embedded in Rust.
- [Lean theorem prover](https://lean-lang.org/) — Interactive proof assistant and programming language.
- [TLA+ resources](https://lamport.azurewebsites.net/tla/tla.html) — Specification language and model checking for concurrent/distributed systems.
- [The Rust Reference](https://doc.rust-lang.org/reference/) — Normative semantics of Rust syntax, types, and behavior.
- [Coq proof assistant](https://coq.inria.fr/) — Interactive theorem prover for mathematics and verified software.
- [Apalache TLA+ model checker](https://apalache-mc.org/) — Symbolic TLA+ model checking.

## Chemistry, Materials & Molecular Computing

- [Rust `uom` documentation](https://docs.rs/uom/latest/uom/) — Compile-time units and dimensional analysis.
- [Rust `nalgebra` documentation](https://docs.rs/nalgebra/latest/nalgebra/) — Linear algebra for molecular geometry and simulation.
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/) — Multi-dimensional arrays for grids, tensors, and fields.
- [Rust `petgraph` documentation](https://docs.rs/petgraph/latest/petgraph/) — Graph algorithms for molecules, reaction networks, and crystals.
- [NIST Chemistry WebBook](https://webbook.nist.gov/chemistry/) — Thermochemical and spectroscopic reference data.
- [SciPy documentation](https://docs.scipy.org/doc/scipy/) — Reference numerical methods for ODE/PDE and optimization.

## Economics, Game Theory & Mechanism Design

- [Rust `statrs` documentation](https://docs.rs/statrs/latest/statrs/) — Distributions and statistical utilities for econometrics.
- [Rust `polars` documentation](https://docs.rs/polars/latest/polars/) — DataFrames for panel/econometric data analysis.
- [Rust `argmin` documentation](https://docs.rs/argmin/latest/argmin/) — Numerical optimization for calibration and estimation.
- [Nobel Prize in Economic Sciences resources](https://www.nobelprize.org/prizes/economic-sciences/) — Accessible summaries of major economics and mechanism-design contributions.
- [NBER working papers](https://www.nber.org/papers) — Empirical and theoretical economics research.

## Linguistics, NLP & Knowledge Graphs

- [Rust `unicode-segmentation` documentation](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/) — Unicode grapheme and word segmentation.
- [Rust `tantivy` documentation](https://docs.rs/tantivy/latest/tantivy/) — Full-text search engine with BM25 ranking.
- [Rust `oxigraph` documentation](https://docs.rs/oxigraph/latest/oxigraph/) — RDF triples, SPARQL queries, and graph storage.
- [Rust `sophia` documentation](https://docs.rs/sophia/latest/sophia/) — RDF/OWL/SPARQL toolkit for Rust.
- [Rust `tokenizers` documentation](https://docs.rs/tokenizers/latest/tokenizers/) — Fast BPE/WordPiece/Unigram tokenizers.
- [W3C RDF 1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/) — RDF graph data model specification.
- [W3C SPARQL 1.1 Query Language](https://www.w3.org/TR/sparql11-query/) — Standard query language for RDF graphs.
- [Universal Dependencies guidelines](https://universaldependencies.org/guidelines.html) — Cross-linguistic morphosyntactic annotation guidelines.

## Neuroscience, Cognition & Brain-Computer Interfaces

- [BCI Society](https://bcisociety.org/) — International society for brain-computer interface research: BCI Meeting, awards, and community resources.
- [Neurodata Without Borders](https://nwb.org/) — Standard data format and ecosystem for neurophysiology and behavioral data.
- [MNE-Python documentation](https://mne.tools/stable/index.html) — Open-source MEG/EEG analysis library: preprocessing, source estimation, time-frequency, and decoding.
- [OpenBCI](https://openbci.com/) — Open-source EEG/EMG/ECG hardware and documentation for BCI prototyping.
- [OpenNeuro](https://openneuro.org/) — Public repository of open neuroimaging datasets (BIDS) for reproducible analysis.
- [PhysioNet](https://www.physionet.org/) — Public physiological signal databases and challenges (EEG, ECG, polysomnography).
- [BrainFacts.org](https://www.brainfacts.org/) — Society for Neuroscience educational resource on brain and nervous system basics.
- [Rust `rerun` documentation](https://docs.rs/rerun/latest/rerun/) — Multimodal logging and visualization SDK for images, point clouds, robotics, and neural data streams.
- [Rust `biquad` documentation](https://docs.rs/biquad/latest/biquad/) — Real-time biquad IIR filters for EEG/audio/biosignal preprocessing.
- [Rust `ndarray-linalg` documentation](https://docs.rs/ndarray-linalg/latest/ndarray_linalg/) — LAPACK-backed linear algebra for `ndarray`: decompositions, linear solves, and SVD.

## Law, Ethics, Privacy & Technology Policy

- [GDPR — official regulation text (EUR-Lex)](https://eur-lex.europa.eu/eli/reg/2016/679/oj) — Authoritative EU General Data Protection Regulation text.
- [gdpr-info.eu — GDPR legal text](https://gdpr-info.eu/) — Final GDPR text article by article with recitals, chapter navigation, and key-issue pages.
- [NIST AI Risk Management Framework](https://www.nist.gov/itl/ai-risk-management-framework) — Govern/Map/Measure/Manage framework for trustworthy AI risk management.
- [European Commission — AI Act overview](https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai) — Official overview of the EU AI Act (Regulation (EU) 2024/1689) and its risk-based framework.
- [NIST Privacy Framework](https://www.nist.gov/privacy-framework) — Risk-based privacy engineering framework for organizations and products.
- [NIST Cybersecurity Framework](https://www.nist.gov/cyberframework) — Widely adopted framework for managing cybersecurity risk.
- [EDPB guidelines and recommendations](https://www.edpb.europa.eu/our-work-tools/general-guidance/guidelines-recommendations-best-practices_en) — European Data Protection Board interpretive guidance on GDPR compliance.
- [CNIL — French data protection authority](https://www.cnil.fr/en) — Practical GDPR guidance, developer resources, and enforcement decisions.
- [Rust `cargo-deny` documentation](https://docs.rs/cargo-deny/latest/cargo_deny/) — Cargo plugin for license, security-advisory, ban, and source policy checks on dependencies.
- [Rust `cedar-policy` documentation](https://docs.rs/cedar-policy/latest/cedar_policy/) — Authorization policy language and evaluation engine for access-control decisions.

## Philosophy, Logic & Decision Theory

- [Stanford Encyclopedia of Philosophy](https://plato.stanford.edu/) — Peer-reviewed reference for philosophy, logic, ethics, and decision theory.
- [SEP — Decision Theory](https://plato.stanford.edu/entries/decision-theory/) — Expected utility, preferences, and philosophical foundations of decision-making.
- [SEP — Game Theory](https://plato.stanford.edu/entries/game-theory/) — Strategic interaction, equilibrium concepts, and applications in philosophy/social science.
- [SEP — Modal Logic](https://plato.stanford.edu/entries/logic-modal/) — Necessity, possibility, possible-worlds semantics, and proof systems.
- [SEP — Classical Logic](https://plato.stanford.edu/entries/logic-classical/) — Propositional and first-order logic semantics, proof theory, and connectives.
- [SEP — Temporal Logic](https://plato.stanford.edu/entries/logic-temporal/) — Reasoning about time and events; foundations for verification and specification.
- [SEP — Paradoxes and Contemporary Logic](https://plato.stanford.edu/entries/paradoxes-contemporary-logic/) — Semantic, set-theoretic, and self-reference paradoxes in modern logic.
- [SEP — Epistemology](https://plato.stanford.edu/entries/epistemology/) — Knowledge, justification, belief, and evidence.
- [SEP — Computability and Complexity](https://plato.stanford.edu/entries/computability/) — Turing machines, decidability, recursive functions, and complexity classes.
- [SEP — Interpretations of Probability](https://plato.stanford.edu/entries/probability-interpret/) — Frequentist, Bayesian, and propensity interpretations of probability.
- [MIT OpenCourseWare — Logic courses](https://ocw.mit.edu/search/?q=logic) — Free university courses covering logic, proof, and foundations.

## Operations Research, Supply Chain & Logistics

- [Google OR-Tools — Optimization hub](https://developers.google.com/optimization) — Tutorials and guides for LP, MIP, routing, scheduling, and CP-SAT tools.
- [Google OR-Tools — MPSolver guide](https://developers.google.com/optimization/lp/mpsolver) — Modeling linear and mixed-integer programs across solvers.
- [Google OR-Tools — Vehicle Routing](https://developers.google.com/optimization/routing/vrp) — Capacity, time-window, and pickup-delivery routing formulations.
- [Google OR-Tools — TSP guide](https://developers.google.com/optimization/routing/tsp) — Traveling-salesman modeling, search strategies, and heuristics.
- [HiGHS optimization solver](https://github.com/ERGO-Code/HiGHS) — Open-source high-performance LP, MIP, and convex QP solver.
- [Rust `good_lp` documentation](https://docs.rs/good_lp/latest/good_lp/) — Linear/MIP modeling API in Rust over multiple solver backends.
- [Rust `highs` documentation](https://docs.rs/highs/latest/highs/) — Safe Rust bindings to the HiGHS LP/MIP solver.
- [Rust `coin_cbc` documentation](https://docs.rs/coin_cbc/latest/coin_cbc/) — Rust bindings to the COIN-OR CBC MIP solver.
- [MIT OCW 6.251J — Introduction to Mathematical Programming](https://ocw.mit.edu/courses/6-251j-introduction-to-mathematical-programming-fall-2009/) — Graduate LP, simplex, duality, and integer optimization course.
- [Optimization Online](https://optimization-online.org/) — Open repository of optimization research papers and preprints.

## Art, Design, Interaction & Storytelling

- [Rust `image` documentation](https://docs.rs/image/latest/image/) — Image encoding, decoding, and pixel manipulation.
- [Rust `kurbo` documentation](https://docs.rs/kurbo/latest/kurbo/) — 2D geometry curves, paths, and transformations.
- [Rust `tiny-skia` documentation](https://docs.rs/tiny-skia/latest/tiny_skia/) — Pure-Rust 2D rendering library (Skia subset) for paths, fills, and strokes.
- [Rust `palette` documentation](https://docs.rs/palette/latest/palette/) — Color spaces, conversions, and perceptual color math.
- [Rust `rodio` documentation](https://docs.rs/rodio/latest/rodio/) — Audio playback and recording for interactive applications.
- [Rust `symphonia` documentation](https://docs.rs/symphonia/latest/symphonia/) — Pure-Rust media container demuxing, format probing, and audio decoding.
- [Rust `accesskit` documentation](https://docs.rs/accesskit/latest/accesskit/) — Cross-platform accessibility tree for GUI toolkits.
- [Rust `unicode-bidi` documentation](https://docs.rs/unicode-bidi/latest/unicode_bidi/) — Unicode bidirectional text algorithm for internationalized UI.
- [Every Layout](https://every-layout.dev/) — Algorithmic CSS layout patterns (stack, cluster, sidebar, switcher) for resilient UI.
- [Inclusive Components](https://inclusive-components.design/) — Accessible component design patterns with progressive enhancement.
- [W3C WAI Tutorials — Forms](https://www.w3.org/WAI/tutorials/forms/) — Accessible forms guidance: labels, grouping, validation, and errors.
- [W3C CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/) — Modern CSS color specification including perceptual and wide-gamut spaces.
