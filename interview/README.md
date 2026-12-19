# Rust Interview Preparation

A self-contained Rust interview course: language theory, runnable examples, Q&A drills, and hands-on exercises. It complements:

- [`../leetcode/`](../leetcode/) — 100 Hard algorithm problems + hints + deep dives
- [`../sort-bench/`](../sort-bench/) — systems performance, NEON, concurrency, Rust/C deep dives
- [`../projects/`](../projects/) — Tokio mini-service, Axum/Serde web API, and CLI/library take-home projects
- [`../tools/quiz_cli/`](../tools/quiz_cli/README.md) — interactive quiz/flashcard runner for this Q&A bank
- [`../ROADMAP.md`](../ROADMAP.md) — recommended end-to-end Rust proficiency roadmap

## Contents

| File | Purpose |
|---|---|
| [`RUST_LANGUAGE_GUIDE.md`](RUST_LANGUAGE_GUIDE.md) | Deep dive into ownership/lifetimes, traits/generics, smart pointers, errors, iterators, concurrency, async/Tokio, unsafe/FFI, cargo/tooling, performance/API design |
| [`QUESTIONS.md`](QUESTIONS.md) | 60+ interview Q&A cards grouped by topic (use `<details>` for self-testing) |
| [`EXERCISES.md`](EXERCISES.md) | Hands-on coding exercises with hints and self-check criteria |
| `src/` | Runnable implementations + unit tests for the core concepts (`cargo test`) |

Run the examples:

```bash
cd interview
cargo test
```

## Learning path (6 sessions)

| Session | Theme | Read | Code / practice |
|---|---|---|---|
| 1 | Ownership, borrowing, lifetimes, Copy/Clone, slices | Guide §1 | `src/ownership.rs`; Exercises 1–3 |
| 2 | Traits, generics, dispatch, operator traits | Guide §2 | `src/traits.rs`; Exercises 4–5 |
| 3 | Smart pointers, interior mutability, arenas, Cow | Guide §3 | `src/smart_pointers.rs` |
| 4 | Errors, iterators, closures | Guide §4–5 | `src/errors.rs`, `src/iterators.rs`; Exercises 6–8 |
| 5 | Threads, Mutex/Condvar, channels, atomics, scoped threads | Guide §6 | `src/concurrency.rs`; Exercises 9–11 |
| 6 | Futures, async/await, Tokio model, unsafe/FFI, cargo/tooling, API design | Guide §7–10 | `src/async_mini.rs`; `../projects/tokio-service`; Exercises 12–16 |

## How to use for interviews

1. **Read each section then close the guide** and answer the matching questions in `QUESTIONS.md` out loud (think-aloud practice).
2. **Type the code** from `src/` yourself (don't copy); compile and fix errors without looking.
3. **Do the exercises** with a 20–30 minute timer; write unit tests as part of your solution (interviewers value tests).
4. **Explain trade-offs:** when would you choose `BTreeMap` over `HashMap`? `Rc<RefCell<T>>` over arena indices? `dyn Trait` over generics? `tokio::spawn` over `std::thread::spawn`?
5. **Mock rounds:** combine one LeetCode problem (30 min) with one Rust concept question (10 min) + code review of your own solution (5 min).

## Company-type emphasis

- **Big tech / Rust-heavy companies:** ownership/lifetimes, traits/generics, `Send`/`Sync`, async internals, unsafe soundness, complexity analysis, testing, system design. Use `QUESTIONS.md` + `../leetcode/docs/` + `../sort-bench/RUST_TECHNIQUES.md`.
- **Small/medium companies & startups:** practical Rust: CRUD CLI/service, error handling, serde/Tokio, tests, reading unfamiliar code, shipping speed. Emphasize `../projects/` and `../leetcode/src/`.
- **Systems/embedded roles:** `sort-bench` (SIMD/atomics/FFI), guide §8 (unsafe/FFI), `#[repr(C)]`, memory layout, no_std considerations.

## Related docs in this repository

- [`../leetcode/HINTS.md`](../leetcode/HINTS.md) and [`../leetcode/docs/rust_patterns.md`](../leetcode/docs/rust_patterns.md) — Rust-specific coding patterns from algorithm work
- [`../sort-bench/RUST_TECHNIQUES.md`](../sort-bench/RUST_TECHNIQUES.md) — deep dive on raw pointers, `UnsafeCell`, atomics, FFI, macros, LLVM findings
- [`../sort-bench/OPTIMIZATIONS.md`](../sort-bench/OPTIMIZATIONS.md) — CPU/memory/SIMD/performance theory
