# Mock Interview Scorecards

Score each dimension **1 (poor) – 5 (excellent)**. Aim to improve one technical and one communication dimension per mock. Re-use after every coding/Rust/system mock.

## A. Coding interview scorecard (45–60 min)

| Dimension | 1 | 3 | 5 | Score | Notes |
|---|---|---|---|---|---|
| Clarifying & constraints | Jumps into code, misses constraints/edge cases | Asks some questions | Clarifies input size, ranges, duplicates, empty, overflow, expected complexity | | |
| Problem framing & examples | No examples | Basic example | Works examples, derives brute force and complexity, identifies bottleneck | | |
| Pattern identification | Stuck / wrong pattern | Finds pattern after hints | Recognizes pattern/invariant quickly, can explain alternatives/trade-offs | | |
| Correctness reasoning | No proof/edge reasoning | Informal correctness | Clear invariant/induction/0-1/greedy exchange proof; dry runs edge cases | | |
| Code quality (Rust) | Uncompilable, unwrap everywhere | Works, some rough edges | Idiomatic: slices/iterators/Option/Result, good names, no unnecessary clone, documented unsafe | | |
| Complexity analysis | Wrong/absent | Mostly right | Accurate time & space including auxiliary structures, amortized notes | | |
| Testing & debugging | No tests | Some asserts | Edge tests, brute-force cross-check, systematic debugging | | |
| Communication | Silent/confusing | Explains while coding | Clear think-aloud, admits uncertainty, asks focused questions, summarizes | | |
| Rust-specific fluency | Fights borrow checker constantly | Some borrow/clone friction | Uses borrow/split/entry/ordered maps/heaps naturally; explains ownership choices | | |

**Overall:** __/45 · **Verdict:** strong hire / hire / borderline / no hire (for self-assessment: what earns hire next time) · **Top 2 fixes:**

## B. Rust language interview scorecard (30–45 min)

| Topic | Score 1–5 | Notes |
|---|---|---|
| Ownership/borrowing/lifetimes explanation & examples | | |
| Traits/generics/dynamic vs static dispatch/object safety | | |
| Smart pointers & interior mutability (`Rc/Arc/Cell/RefCell/Mutex/Cow/Pin`) | | |
| Errors, `Result`/`?`/custom error APIs | | |
| Iterators/closures laziness & zero-cost abstraction | | |
| Concurrency (`Send/Sync`, Mutex/Condvar, channels, atomics orderings) | | |
| Async/await, `Pin`, Tokio model, cancellation/blocking pitfalls | | |
| Unsafe/FFI/soundness reasoning | | |
| Cargo/tooling/testing/clippy/CI/profiling | | |
| Performance/API design/idiomatic Rust | | |

**Evidence of depth:** real code/project explanation, exact API behavior, trade-offs, debugging story. **Weak spots to study:**

## C. Project / system-design & behavioral scorecard (30–45 min)

| Dimension | Score 1–5 | Notes |
|---|---|---|
| Problem framing & requirements | | |
| Architecture & data flow clarity (timeouts, retries, backpressure, persistence, concurrency) | | |
| API/data model design & failure modes | | |
| Scalability/reliability/testing/observability (metrics, logs, errors) | | |
| Rust-specific choices (async runtime, concurrency primitives, ownership, error model, dependencies) | | |
| Depth of trade-off reasoning (when not to use async, locks vs channels, boxes vs arenas) | | |
| Communication & ownership story (decisions, debugging, what you'd change) | | |

Use `projects/task-cli` (CLI/library) and `projects/tokio-service` (async service) as talking points.

## D. Behavioral & ownership quick rubric

- STAR structure (Situation, Task, Action, Result) with measurable result.
- Conflict/failure story showing debugging, data, and learning.
- Can explain one design decision you'd now do differently and why.
- Enthusiasm/curiosity about Rust idioms/performance/systems.

## Review ritual

1. Fill scorecards immediately after mock.
2. Write 1–3 post-mortem rows in [`POSTMORTEM.md`](POSTMORTEM.md).
3. Pick next mock sets in [`MOCK_SETS.md`](MOCK_SETS.md) targeting the lowest dimensions.
4. Re-read one deep dive in [`docs/`](docs/README.md) or [`../interview/RUST_LANGUAGE_GUIDE.md`](../interview/RUST_LANGUAGE_GUIDE.md) for the weakest concept.
