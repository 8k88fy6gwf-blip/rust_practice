# Self-Study Path: Rust from First Principles

> A guided route from "I can write a for loop" to "I can design a sound, fast, production-grade Rust system" — with primers, projects, and feedback loops at every step.

---

## How to Use This Path

This is not a list of links to skim. Each stage has three parts:

1. **Read** one primer to build a mental model.
2. **Build** one or two catalogue projects that force you to apply it.
3. **Recall** with the study decks until the model answers questions without notes.

Work in short cycles: 25–45 minutes of reading, then 45–90 minutes of coding, then 10 minutes of active recall. The projects are graded by hidden tests — treat a failing test as a precise question about your model, not a verdict on your ability.

The route is spiral, not linear. Ownership comes first, but you will revisit it at every later stage. When a concept feels shaky, go back one rung rather than pushing through confusion.

---

## Stage 0 — Orientation and Tooling

**Goal:** be able to create, build, test, and debug a crate without friction.

- Install the stable toolchain with `rustup`, add `clippy`, `rustfmt`, and the `wasm32-unknown-unknown` target.
- Learn `cargo new`, `cargo check`, `cargo test`, `cargo run`, `cargo doc --open`, and `cargo clippy -- -D warnings`.
- Learn to read a compiler error from top to bottom: error code, primary span, expected/found types, and the "help" suggestions. Ask for the smallest failing example (`cargo check` is faster than `cargo run`).
- Set up an editor with rust-analyzer and format-on-save.

**Practice:**

- Write a CLI that reads lines from stdin and prints summary statistics (count, min, max, mean) using only `std`.
- Deliberately trigger and fix: a moved-value error, a borrow error, a type mismatch, and an unused-result warning.

**Done when:** you can explain the difference between a compile error and a runtime panic, and you reach for `cargo check` before `cargo run`.

---

## Stage 1 — Values, Ownership, and Borrowing

**Read:** [Values, Ownership & Borrowing](09_rust_values_ownership_borrowing.md)

**Core mental model:**

- A value has a place, a type, and an owner.
- Moving transfers ownership; `Copy` duplicates bits; `Clone` is explicit and possibly expensive.
- Shared references `&T` are read-only and may alias; mutable references `&mut T` are exclusive.
- The borrow checker proves that references never outlive their referents and that aliasing and mutation never overlap.

**Practice projects (Tier 0):**

- `0.01` temperature converter through `0.06` — get fluent with functions, control flow, and `Option`/`Result`.
- Any project whose title mentions ownership, borrowing, slices, or iterators.
- Rewrite a `Vec`-heavy loop using slice patterns and iterator adapters until it allocates less and reads better.

**Common traps to expect:**

- Indexing with `usize` instead of iterating; try `for (i, item) in items.iter().enumerate()`.
- Returning `&str` from a function that builds a `String`; return `String` or take a lifetime param.
- Trying to push to a `Vec` while holding a reference into it. Clone the needed value or restructure with `split_at_mut`.

**Done when:** you can predict whether a snippet compiles before running `cargo check`, and you can explain each borrow error in terms of who owns what.

---

## Stage 2 — Types, Traits, and Generics

**Read:** [Types, Traits & Generics](10_rust_types_traits_generics.md)

**Core mental model:**

- `struct` names a product of fields; `enum` names a sum of alternatives. Model illegal states out of existence with enums.
- Traits describe shared behavior; generics are compile-time polymorphism (monomorphization); `dyn Trait` is runtime polymorphism with a vtable.
- Iterators and closures are zero-cost abstractions; combinators encode control flow as values.
- Associated types and `impl Trait` make APIs expressive without leaking implementation details.

**Practice projects:**

- A small expression parser/evaluator with an AST enum and an evaluator over `&Expr`.
- A generic ring buffer or LRU cache with trait bounds and iterator implementations.
- Implement `Display`, `FromStr`, `From`, and `Iterator` for a custom type.

**Done when:** you can choose between `impl Trait`, `<T: Trait>`, and `dyn Trait` with a reason, and you can implement `Iterator` by hand.

---

## Stage 3 — Errors, Resources, and RAII

**Read:** [Errors, Resources & RAII](11_rust_errors_resources_raii.md)

**Core mental model:**

- `Option<T>` models absence; `Result<T, E>` models fallible operations; `?` propagates with conversion via `From`.
- Library errors are typed enums (or `thiserror`-style), application errors can be boxed or `anyhow`.
- `Drop` ties cleanup to ownership; RAII is how files, locks, and guards release resources on every path, including panics.
- `panic!` is for programmer bugs, not expected I/O failures.

**Practice projects:**

- Parse a CSV/JSON-like file with line numbers in error messages, returning a custom `Error` enum.
- Build a `Config` loader with defaults, validation, and clear errors.
- Write a guard type that unlocks a mutex or logs scope exit on `Drop`.

**Done when:** you never write `.unwrap()` in library code without a comment explaining why it cannot fail, and you can design an error enum callers can match on.

---

## Stage 4 — Lifetimes, Smart Pointers, Interior Mutability

**Read:** [Lifetimes, Smart Pointers & Interior Mutability](12_rust_lifetimes_smart_pointers.md)

**Core mental model:**

- Lifetime annotations describe relationships between borrows; they never change runtime behavior.
- `Box<T>` owns heap data and enables recursive types; `Rc<T>` shares ownership single-threaded; `Arc<T>` shares across threads.
- `RefCell<T>` and `Cell<T>` move borrow checking to runtime; combine with `Rc` for graph-like structures.
- `Cow<'a, str>` delays allocation; `Pin` stabilizes addresses for self-referential/async types.

**Practice projects:**

- A doubly linked list or tree using `Rc<RefCell<Node>>`, then note the `Weak` cycle problem and break it.
- A zero-copy tokenizer returning borrowed slices with explicit lifetimes.
- A small plugin registry using `Box<dyn Trait>` or `Rc<dyn Trait>`.

**Done when:** you can explain when `Rc<RefCell<T>>` is the right tool and when it is a design smell, and why `Weak` prevents reference cycles.

---

## Stage 5 — Concurrency and Async

**Read:** [Concurrency & Async](13_rust_concurrency_async.md)

**Core mental model:**

- `Send` means a type can move across threads; `Sync` means `&T` can be shared across threads.
- `Mutex`/`RwLock` guard shared mutation; lock guards are RAII; never hold a lock across `.await`.
- Channels move messages; message passing avoids many shared-state races.
- A `Future` is a state machine polled by an executor; async is cooperative and cancellation-safe only if you design for it.
- Scoped threads let workers borrow the stack; Tokio tasks must be `'static` and spawned with `tokio::spawn`.

**Practice projects:**

- A parallel file word-count using `std::thread::scope` and chunk splitting.
- A bounded thread-pool or work queue using `Mutex<VecDeque<T>>` + `Condvar`.
- A tiny async echo server with Tokio, plus graceful shutdown and a timeout.

**Done when:** you can spot a deadlock risk, explain why holding a `MutexGuard` across `.await` is a bug, and write a custom future or stream poll function by hand.

---

## Stage 6 — Unsafe, FFI, and Soundness

**Read:** [Unsafe Rust & FFI](14_rust_unsafe_ffi.md)

**Core mental model:**

- `unsafe` does not turn off the borrow checker; it unlocks five capabilities and shifts the burden of proof to you.
- Every `unsafe` block needs a safety comment stating the invariants relied on.
- Layout, alignment, aliasing, initialization, and unwind safety are the recurring hazards.
- Safe abstractions over unsafe internals must uphold their public contract under all safe inputs; test with Miri and fuzzers.

**Practice projects:**

- Implement a `Vec`-like growable buffer with `MaybeUninit`, proper `Drop`, and `unsafe` safety comments.
- Read a binary format with manual little-endian decoding and `#[repr(C)]` structs.
- Wrap a tiny C library with `extern "C"`, `build.rs`, and a safe Rust API.

**Done when:** you can list the five things `unsafe` lets you do, explain variance and `Send`/`Sync` unsoundness, and run Miri on your test suite.

---

## Stage 7 — Cargo, Modules, Testing, and Craft

**Read:** [Cargo, Modules & Project Craft](15_rust_cargo_modules_craft.md)

**Core mental model:**

- Modules and visibility (`pub`, `pub(crate)`, `pub(super)`) shape an API; re-exports create a clean facade.
- Cargo workspaces, features, profiles, and dependency hygiene are part of design.
- Tests live in `#[cfg(test)]` modules and `tests/` integration tests; doctests document and verify examples.
- Good APIs are hard to misuse: use newtypes, typestates, `#[must_use]`, and narrow signatures.

**Practice projects:**

- Split a single-file program into a library crate plus a binary crate with integration tests and doctests.
- Add feature flags and run `cargo test --all-features` and `cargo doc --no-deps`.
- Design a small public API and write a README example that compiles as a doctest.

**Done when:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo doc --no-deps` all pass cleanly on your projects.

---

## Stage 8 — Domain Tracks (Pick Two)

After the core path, branch into the domains that interest you:

| Track | Primers | Catalogue tiers | Suggested first project |
| :--- | :--- | :--- | :--- |
| Systems & performance | [Systems primer](06_systems_memory_and_concurrency.md), [Perf guide](../../sort-bench/OPTIMIZATIONS.md) | Tier 2, 4 | Arena allocator, work-stealing pool, bytecode VM |
| Low-level Rust | [Low-level primer](16_low_level_rust_systems.md) | Tier 4, Tier God | Custom allocator, `io_uring` echo server, lock-free ring buffer |
| GPU compute | [GPU kernel primer](17_gpu_kernel_programming.md) | Tier 2, 5, God | `wgpu` compute GEMM, tiled FlashAttention, GPU particle sim |
| ML & LLM | [Frontier ML/LLM primer](18_frontier_ml_llm.md), [Candle & Burn primer](20_rust_ml_candle_burn.md) | Tier 3 (autograd, GGUF), Tier God (MoE) | Micrograd in Rust, tiny GPT with Candle, Burn training loop |
| DeepSeek-style architectures | [DeepSeek primer](19_deepseek_innovations.md), [ML Labs](../../ml-labs/README.md) | Tier God | MLA attention, fine-grained MoE router, GRPO trainer |
| Embedded & robotics | [Embedded docs](../../embedded/README.md) | Tier 3 | `no_std` driver + simulator |

---

## Stage 9 — Grandmaster Projects

The highest tiers test architecture, not trivia. Pick one and commit to a full build:

- **Kernel / VMM / emulator:** projects `61–100` in Tier 4 and 5.
- **Distributed systems:** Raft, LSM tree, vector database, message broker.
- **Frontier ML systems:** FlashAttention, sparse MoE fabric, differentiable renderer.
- **Verification and cryptography:** FHE engine, post-quantum suite, zkVM, formally verified microkernel.

Work loop for a grandmaster project:

1. Write a one-page design: invariants, data layout, public API, failure modes.
2. Build the smallest vertical slice that passes the first test.
3. Add tests for edge cases before adding features.
4. Profile or use Miri/loom/sanitizers where relevant.
5. Write a short postmortem: what assumption was wrong, and how you found it.

---

## Weekly Rhythm and Recall

| Day | Focus |
| :--- | :--- |
| Mon | Read a new primer section; take notes in your own words |
| Tue | Project work; aim for one passing milestone |
| Wed | Study deck: due cards + cards you flagged |
| Thu | Project work; refactor and add tests |
| Fri | Review the week's compiler errors; write down the patterns |
| Sat | Longer project session or a new stretch exercise |
| Sun | Rest or light reading; plan next week's target |

Use the **Study** view in the web studio (or `tools/quiz_cli` in a terminal) to schedule due cards. Spaced repetition works best when you attempt an answer before revealing it, even if the attempt is incomplete.

---

## A Compact Diagnostic Checklist

When you are stuck, ask:

1. **What is the type here?** Write it down. Add an annotation if inference is ambiguous.
2. **Who owns this value?** Is it moved, borrowed, or copied?
3. **Which lifetime is too short?** Name the reference and its referent.
4. **What invariant does this `unsafe` rely on?** Can a safe caller violate it?
5. **Is the complexity acceptable?** Measure before optimizing; check allocations.
6. **What does the test actually assert?** Read the assertion message, not just the failing line.

---

## Success Criteria

By the end of this path you should be able to:

- Read and write idiomatic Rust without fighting the borrow checker on every line.
- Choose data structures and ownership models deliberately (arena vs `Box`, `Rc` vs `Arc`, `Vec` vs `VecDeque`).
- Design error types that callers can match on and understand.
- Write concurrent code with clear synchronization and cancellation semantics.
- Justify every `unsafe` block with a proof sketch and verify with tools.
- Build, test, document, and ship a Rust crate from scratch.

The catalogue projects and hidden tests are your feedback loop. The primers are your map. The study decks keep the map fresh in memory.
