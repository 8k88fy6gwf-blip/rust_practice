# Primer 28: Testing, Fuzzing & Verification — Engineering Confidence in Correct Software

> From the testing pyramid to property-based tests, coverage-guided fuzzing, deterministic simulation, mutation testing, model checking, and formal verification — a practical guide to deciding what evidence you need and choosing the cheapest tool that gives it.

---

## 0. Roadmap and how to use this primer

Tests are evidence, not proof. Different bugs need different evidence: a pure function needs unit/property tests; a parser needs fuzzing; a concurrent data structure needs model checking; a consensus protocol might need TLA+ or simulation; a safety-critical kernel might need formal refinement. This primer teaches the toolbox and when to reach for each tool.

| Stage | Tool / idea | Finds… |
| :---: | :--- | :--- |
| 1 | Examples & assertions | obvious logic mistakes and regressions |
| 2 | Test design & boundaries | edge cases, equivalence classes, interactions |
| 3 | Property-based testing | subtle invariants across generated inputs |
| 4 | Snapshot & golden tests | formatting, CLI, compiler and output regressions |
| 5 | Coverage-guided fuzzing | crashes, panics, hangs, memory bugs on hostile input |
| 6 | Concurrency testing | races, deadlocks, ordering bugs (loom, shuttle) |
| 7 | Deterministic simulation | distributed/async protocols under delay, loss, restart |
| 8 | Benchmarks & perf tests | regressions, algorithmic scaling, allocation noise |
| 9 | Mutation & coverage analysis | blind spots in your test suite itself |
| 10 | Model checking & formal verification | design bugs and proofs over all executions |

Companion reading in this repo: [Primer 23 — Compilers, Interpreters & VMs](23_compilers_interpreters_vms.md), [Primer 24 — Operating Systems Internals](24_operating_systems_internals.md), [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md), and [Primer 27 — Cryptography & Security](27_cryptography_security.md).

---

## 1. The economics of testing

- **Cost curve:** a bug caught by a unit test costs minutes; in integration, hours; in production, days plus reputation. But tests have ongoing maintenance cost, so test *behavior and contracts*, not implementation details.
- **The testing pyramid (roughly):** many fast unit tests (no I/O), fewer integration tests (real DB/HTTP via test containers or in-process fakes), a few end-to-end tests (critical user journeys). Test at the lowest level that can observe the behavior, and keep a thin layer of high-level tests that prove the system works together.
- **Test doubles:** fakes (in-memory implementations of an interface — best for domain logic), stubs (canned answers), mocks (verify interactions — use sparingly), and spies. Prefer real implementations with controllable clocks/network where possible; over-mocking tests implementation instead of behavior.
- **Determinism and isolation:** tests must not depend on wall-clock time, random order, network, shared state, or temp paths. Inject clocks/RNGs, use per-test temp dirs (`tempfile`), run in parallel safely, and reset global state. A flaky test is worse than no test — fix or quarantine immediately.
- **Assertions:** test one concept per test with a descriptive name (`parse_rejects_trailing_comma`, not `test_parse_2`); assert on values and error variants, not stringified messages; include a failure context/message. Rust: `assert_eq!`, `matches!`, `#[should_panic(expected = "...")]` sparingly, `Result` returns from tests for `?`.
- **Test organization:** unit tests in `#[cfg(test)] mod tests` next to the code (access private internals); integration tests in `tests/*.rs` using only the public API; doc tests (`///` examples) that compile and run as tests; examples under `examples/` serve as executable docs. `cargo nextest` runs tests faster and isolates processes; `cargo test --workspace --all-features` in CI.
- **What to test first:** invariants (e.g. sorted, balanced, conserved totals), boundaries (empty, one, max, overflow, Unicode), error paths, round-trips (serialize/deserialize, encode/decode), idempotence, and every bug found in production becomes a regression test.

---

## 2. Test design and edge cases

Good tests come from systematic thinking about inputs and state, not from adding one test per line of code.

- **Equivalence partitioning:** group inputs that should behave the same (`valid email`, `too long`, `missing @`); test one representative per class.
- **Boundary value analysis:** test at, just below, and just above every boundary (0, 1, len-1, len, len+1, `i32::MAX`, `u64::MAX`, empty string, one char, Unicode multi-byte, combining marks, NUL bytes).
- **Decision tables & state transitions:** enumerate condition combinations and valid/invalid state transitions; a state machine with N states suggests test each transition at least once plus illegal transitions.
- **Error paths:** invalid UTF-8, truncated input, permission denied, disk full, timeouts, cancelled futures, retries, partial writes, connection resets. Often the error path is what production hits first.
- **Round-trip and metamorphic properties:** parse(print(x)) == x, compress/decompress, encrypt/decrypt, sort is idempotent and permutation-preserving, reversing twice is identity, scaling inputs scales work predictably.
- **Concurrency tests:** interleavings are rare; explicit barriers and stress loops can help, but model checkers (loom) are far better at exploring schedules.
- **Rust-specific test notes:**
  - `#[test]` functions run in parallel by default; share nothing mutable.
  - `cargo test -- --nocapture` shows output; `--test-threads=1` for serial debugging.
  - `insta` snapshot tests for structured output; `pretty_assertions` for readable diffs.
  - `rstest` for fixtures/parameterized tests; `test-case` for table-driven cases; `proptest`/`quickcheck` for properties; `mockall`/`wiremock` for APIs when needed.
  - Doc tests catch documentation rot and API ergonomics problems.
  - `#[cfg(test)]` code still adds compile time; keep heavy fixtures in integration tests.

---

## 3. Property-based testing

Instead of choosing example inputs, state a property that must hold for **all** valid inputs and let a generator search for counterexamples (then **shrink** them to a minimal failing case).

- **Properties to look for:**
  - *Invariants:* `len()` matches iteration count; a balanced tree stays balanced; totals are conserved.
  - *Round-trips:* decode(encode(x)) == x for every x (and encode(decode(bytes)) when canonical).
  - *Oracle comparisons:* compare your optimized/SIMD/hash-map implementation against a simple reference oracle on the same inputs (differential testing).
  - *Metamorphic:* adding an element and removing it restores the original; sorting doesn't change the multiset; parsing with extra whitespace gives the same AST.
  - *Idempotence:* `f(f(x)) == f(x)` (formatting, normalization, deduplication).
  - *Commutativity/associativity:* merge(a, b) == merge(b, a) for CRDTs; grouping doesn't change sum.
  - *No-panic / type-preservation:* arbitrary byte slices never panic the parser; generated values stay within bounds.
- **Generators & shrinking:** `proptest` uses strategies (`any::<T>()`, `prop::collection::vec`, `prop::option::of`, custom `prop_map`/`prop_filter`) and shrinks toward simpler values. `arbitrary` derives structured generators from bytes (shared with fuzzing). Bias generators toward interesting values (0, max, small/large collections) with `prop_oneof` and weighted strategies.
- **Determinism and regression files:** proptest saves failing seeds under `proptest-regressions/` and reruns them automatically. Commit those files.
- **Limits:** properties only cover what you state; check the oracle itself; generator complexity can hide bugs; keep runtime bounded in CI and run longer fuzz campaigns nightly.

```rust
use proptest::prelude::*;

fn encode(input: &[u8]) -> Vec<u8> {
    // toy length-prefixed framing
    let mut out = Vec::new();
    out.extend_from_slice(&(input.len() as u32).to_be_bytes());
    out.extend_from_slice(input);
    out
}

fn decode(bytes: &[u8]) -> Option<Vec<u8>> {
    let len = u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
    let body = bytes.get(4..4 + len)?;
    if bytes.len() == 4 + len { Some(body.to_vec()) } else { None }
}

proptest! {
    #[test]
    fn roundtrip_is_identity(input: Vec<u8>) {
        prop_assert_eq!(decode(&encode(&input)), Some(input));
    }

    #[test]
    fn decode_never_panics(arbitrary in prop::collection::vec(any::<u8>(), 0..256)) {
        let _ = decode(&arbitrary);
    }
}
```

---

## 4. Snapshot, golden, and differential testing

- **Snapshot tests** (`insta`): serialize structured output (ASTs, diagnostics, JSON, rendered Markdown) and compare against a committed `.snap` file; review diffs with `cargo insta review`. Great for diagnostics/CLI output where assertions would be verbose; brittle if output includes timestamps/paths — normalize first.
- **Golden files:** input file + expected output file (compilers, parsers, protocol codecs, renderers). Regenerate with an explicit `UPDATE_GOLDEN=1` flag, never silently.
- **Differential testing:** run two implementations on the same inputs and compare (`rust_decimal` vs `f64`, SIMD vs scalar, new optimizer vs interpreter, different JSON parsers, SQLite vs your engine). Random and fuzzed inputs make this extremely effective. Where no oracle exists, use **metamorphic testing**.
- **Approval tests** for CLI tooling and reports: human review of the diff is the assertion.
- **Test data builders:** deterministic builders/fixtures (`fixture_user().with_email(...)`) keep tests readable and valid; keep fixtures minimal and local to tests.

---

## 5. Coverage-guided fuzzing

Fuzzing feeds mutated inputs into your program and keeps inputs that discover new code paths. For memory-safe Rust, bugs show up as panics, `unwrap` failures, integer overflow in debug, OOM/hangs (use timeouts), assertions, and logic errors flagged by differential oracles.

- **How it works:** a harness consumes arbitrary bytes; the fuzzer (libFuzzer via `cargo-fuzz`, or AFL++ via `afl.rs`) tracks coverage instrumentation and evolves a corpus. `arbitrary` maps bytes into structured types with `Arbitrary` derive. Structure-aware fuzzing (a custom byte decoder that respects grammar/length invariants) reaches deeper paths.
- **Targets for this kind of repo / typical Rust code:** parsers (JSON, Markdown, YAML, HTTP, DNS, protobuf), binary codecs (varints, CIDR, checksums), compression (decompression bombs!), image/media decoders, diff/patch logic, FFI wrappers, and any `unsafe` block. For parsers, use fuzz targets that assert "never panic" and round-trip properties.
- **Corpus and regressions:** seed with valid examples; commit new corpus entries or convert crashes to unit tests (`fuzz/artifacts/`); run short fuzz sessions in CI (time-bounded) and longer ones nightly/weekly. `cargo fuzz run target -- -max_total_time=60`.
- **Sanitizers:** Rust's memory safety removes many memory bugs, but `unsafe` can still violate invariants; run fuzz targets under Miri for small inputs, or with ASan (`-Zsanitizer=address`) on nightly for FFI/C libraries. UBSan catches C-side UB.
- **Hangs & resource exhaustion:** set `-timeout=2`, limit input size, and check allocation limits. A parser that takes 2^N time on nested input is a DoS bug.
- **Fuzzing other properties:** use fuzz inputs with a **differential oracle** (fuzz two implementations and compare) or **metamorphic relations** when the target doesn't crash.
- **Tooling:** `cargo-fuzz` (libFuzzer, LLVM coverage), `afl.rs`, `honggfuzz-rs`, `arbitrary`, `libfuzzer-sys`, OSS-Fuzz for continuous fuzzing of open-source projects (many Rust crates are onboarded).

---

## 6. Testing concurrency and async code

Concurrency bugs are nondeterministic and rare in normal test runs; you need to control the scheduler.

- **Unit-level races:** `loom` model-checks concurrent Rust code by exploring all interleavings of atomics, mutexes, channels, and thread spawns (bounded). Structure code so it can run under `cfg(loom)` with `loom::sync` types; test critical lock-free structures and custom synchronization with small thread/operation counts.
- **Shuttle** (from AWS) is a randomized concurrency model checker with better scaling than loom for some workloads; `loom` is exhaustive within its bounds.
- **Deterministic simulation testing (DST):** run the entire system on a simulated executor/network/clock/disk with a seed; inject faults (message delay/drop/duplicate/reorder, process crash/restart, clock jumps). Any failure should be reproducible from the seed. Rust ecosystem: `turmoil` (simulated Tokio network/hosts) for distributed services, `madsim`, custom `tokio::time::pause()` + mock I/O for single-process code. FoundationDB and TigerBeetle popularized this approach; it finds bugs no unit test will.
- **Stress tests & race detectors:** many threads doing random operations on a shared structure with invariants checked at the end; `cargo miri` for UB in tests; ThreadSanitizer (nightly, `-Zsanitizer=thread`) for data races in unsafe/FFI code (note: TSan and Rust atomics support is improving; loom/DT are usually more actionable for Rust).
- **Async pitfalls to test:** cancellation safety (drop a future at every `.await` and check invariants — `tokio::select!` branches, timeouts), backpressure (bounded channels filling), shutdown/drain behavior, panic isolation in spawned tasks, and timeouts/time warps (`tokio::time::pause`, `advance`).
- **Property + concurrency:** linearizability checking of concurrent histories (e.g. `porcupine`/`stateright`); verify a queue/register behaves like a sequential spec under all interleavings.

---

## 7. Benchmarks and performance testing

Performance is a feature; regressions creep in silently. Separate *benchmarks* (measure) from *performance tests* (fail CI when a threshold regresses).

- **Methodology:** measure after a warm-up, run enough iterations for statistical confidence, pin CPU frequency/governor where possible, and report distributions (median, p95/p99) not just means. Avoid dead-code elimination with `std::hint::black_box`.
- **Tools:**
  - `criterion` — statistical benchmarking with confidence intervals, plots, and regression detection vs saved baselines; supports async and custom measurement.
  - `divan` — lightweight, low-overhead benchmarking with allocation profiling.
  - `iai-callgrind` — instruction/cache/branch counts via Valgrind/Callgrind; much less noisy in CI than wall-clock benchmarks.
  - `cargo bench`, `perf stat`/`perf record`, flamegraph (`cargo flamegraph`), DHAT/heaptrack for allocations, `dhat` crate for allocation profiling.
- **Benchmark hygiene:** benchmark realistic sizes and hot paths, include setup separately (`iter_batched`), test scaling (N vs 2N), and check allocations. A benchmark that takes seconds per CI run drains time; keep microbenchmarks out of PR CI and run macro/instruction benchmarks there.
- **Performance regression tests:** compare against thresholds with tolerance or against stored baselines; track benchmark history over time (e.g. `critcmp`, Bencher.dev, custom JSON artifacts). Fix noise sources before enforcing thresholds.
- **Profiling workflow:** measure → find the dominant cost (perf/flamegraph) → hypothesize → change one thing → re-measure. Optimize algorithms and memory access before micro-optimizations; check generated assembly with Compiler Explorer/cargo-asm when needed (see [Primer 16 — Low-Level Rust Systems](16_low_level_rust_systems.md)).

---

## 8. Coverage, mutation testing, and evaluating test quality

- **Line/branch coverage:** `cargo llvm-cov` (or `grcov`/tarpaulin) shows executed lines/branches/regions. Coverage is a *negative* indicator: low coverage means untested code; 100% coverage does not mean correct code. Focus on untested error paths and branches rather than chasing a number.
- **Mutation testing:** `cargo-mutants` mutates your source (replace `+` with `-`, return `true`/`false` swapped, delete calls, replace conditions) and checks whether tests fail. Surviving mutants reveal assertions that don't actually verify behavior. Run on critical modules or nightly; equivalent mutants can be ignored with attributes.
- **Test quality checklist:** would tests still pass if the feature were broken? Do assertions check actual values? Are error cases tested? Are tests deterministic and fast enough to run on every save/commit?
- **Flaky test policy:** detect via reruns/reports; root-cause (time, ordering, ports, shared temp files, random seeds, async timeouts), fix, and only quarantine with an owner and expiry. Never normalize flakiness by retrying everything.
- **Property/fuzz coverage:** measure fuzzer coverage growth; keep corpus seeds; mutate harness as code changes.

---

## 9. Model checking and formal verification

When the state space is huge or the cost of failure is high, use mathematical methods.

- **Lightweight formal methods (design level):** **TLA+ / PlusCal** for protocols and distributed algorithms; **Alloy** for relational/structural models; **P** for state machines. You write a specification, model-check safety/liveness properties (TLC/Apalache), and get counterexample traces. Used at AWS (S3/DynamoDB), Microsoft, and in Raft/Paxos analyses. Great for consensus, locking, and cache coherence.
- **Model checking Rust code:** **Kani** compiles to CBMC and checks assertions/overflow/UB for bounded inputs (bounded model checking), with `#[kani::proof]` harnesses; **Stateright** model-checks actor/distributed systems in Rust with a UI explorer. These find panics, arithmetic overflow, and unreachable error branches.
- **Static verification / contracts:** **Creusot** (Why3-based, annotations via `#[requires]`/`#[ensures]`/`#[invariant]`), **Prusti** (Viper-based), **Verus** (SMT-based, supports a subset of Rust with specs), **Flux** (refinement types), **Kani** for bounded checks, **MIRAI** abstract interpretation. They verify properties for *all* inputs (with assumptions), at the cost of annotation effort and tool maturity limits. Best targets: crypto/constant-time code, unsafe data structures, memory/format invariants, protocol state machines.
- **Proof assistants:** Coq/Lean/Isabelle/F* for machine-checked proofs (CompCert compiler, seL4 kernel, HACL* crypto). High effort; used for foundational components or where certification requires it.
- **Contract testing across services:** consumer-driven contracts (Pact) and schemathesis/property-based API tests validate service boundaries without full formal methods.
- **When to use what:** quick invariants → property tests; untrusted input → fuzzing; concurrency → loom; distributed/async protocol → simulation + TLA+; unsafe/crypto/financial logic → Kani/Verus/Prusti; safety certification → full formal verification.

---

## 10. CI, automation, and test hygiene

- **CI pipeline stages:** formatting (`cargo fmt --check`), lints (`cargo clippy -- -D warnings`), unit/integration tests (`cargo nextest run --workspace --all-features`), doc tests, docs link checks (`scripts/check_docs.py`), dependency policy (`cargo deny check`), security audit (`cargo audit`), coverage report, fuzz smoke (time-bounded), and doc build (`cargo doc --no-deps`).
- **Caching & speed:** cache Cargo registries/target dirs, split jobs by crate/platform, use `nextest` process isolation and retries only for known infrastructure faults, shard tests. Keep PR feedback under ~10 minutes; push long fuzzing, mutation, and perf runs to nightly/scheduled workflows.
- **Cross-platform / feature matrices:** test Linux/macOS/Windows where supported, `--all-features` plus `--no-default-features` (feature gates often break), MSRV checks, and embedded targets (`thumbv7em-none-eabihf` etc.) for `no_std` crates.
- **Hermetic builds:** pin toolchains (`rust-toolchain.toml`), commit lockfiles for binaries, avoid network in tests, use Docker/testcontainers or in-process emulators, control time/zones/locale/env.
- **Test reporting & ownership:** surface failures clearly with logs/artifacts; assign owners for flaky tests; track coverage/mutation trends; retain fuzz corpora; run postmortem action items as regression tests.
- **Documentation of tests:** explain *why* tricky tests exist in a comment; link to the bug/issue; keep test names as behavior specs.

---

## 11. Build-your-own project ladder

1. **Property-test a data structure:** implement a `HashMap`/BTree/ring buffer and property-test it against `std` on random operation sequences (insert/remove/get/iterate).
2. **Fuzz a parser:** write a JSON/CIDR/HTTP parser, add `cargo-fuzz` targets for no-panic + round-trip, seed a corpus, and fix every crash (keep regressions as unit tests).
3. **Snapshot a compiler:** add insta snapshot tests for AST/IR/diagnostics of your Primer 23 mini-compiler; add `--no-opt` differential tests comparing interpreter vs compiler.
4. **Loom a lock-free stack:** implement a Treiber stack with atomics and verify it under `loom` with 2–3 threads; inject panics and compare against a sequential model.
5. **Simulate a distributed KV:** use `turmoil` to run three Raft-ish nodes with partitions/drops/crashes and check linearizability of operations; shrink failing seeds into regression tests.
6. **Mutation-test a module:** run `cargo-mutants` on a core crate, examine surviving mutants, and add assertions to kill them.
7. **Benchmark a hot loop:** build a `criterion` or `divan` benchmark for a sorting/hashing routine; optimize it and add an `iai-callgrind` instruction-count regression gate.
8. **Model-check a protocol:** write a small TLA+ spec for a two-phase commit or leader election and find a bug with TLC; implement the fix in Rust and test it.
9. **Verify an unsafe structure with Kani/Verus:** prove bounds/aliasing invariants for a ring buffer or `Vec` wrapper; add a CI job for the proof harness.
10. **Build a CI quality gate:** combine fmt/clippy/nextest/deny/audit/docs/fuzz-smoke/coverage into a workflow with artifacts and clear failure output.

---

## 12. Common pitfalls and glossary

- **Testing implementation instead of behavior:** tests break on refactors and miss real bugs; assert on public behavior and invariants.
- **Over-mocking:** mocks encode assumptions about calls; prefer fakes or real components with test doubles at the boundary.
- **Ignoring error paths:** most production incidents live in the branches tests skip.
- **Flaky tests:** time, randomness, ordering, ports, shared state; fix root causes, inject clocks/RNG.
- **Chasing 100% coverage:** coverage measures execution, not correctness; mutation testing and properties measure strength.
- **Fuzzers without oracles:** "didn't crash" misses logic bugs; add invariants, differential oracles, and round-trip checks.
- **Unbounded test/fuzz runtimes:** cap iterations/time; keep PR CI fast and push deep runs to schedules.
- **Formal methods as a silver bullet:** specs can be wrong; keep the verified core small, connect it to tests at the boundaries.
- **Skipping the regression test for a fixed bug:** every incident should leave a test behind.

Glossary: **Arbitrary** (byte-to-type generator for fuzzing), **Bounded model checking** (Kani/CBMC), **Differential testing** (compare implementations), **DST** (deterministic simulation testing), **Fake/stub/mock**, **Flaky test**, **Golden/snapshot test**, **libFuzzer/AFL++** (coverage-guided fuzzers), **Linearizability checking** (Porcupine/Knossos), **Loom** (concurrency model checker), **Metamorphic testing**, **Mutation testing** (`cargo-mutants`), **Property-based testing** (proptest/quickcheck), **Refinement types** (Flux), **Shrinking**, **TLA+**, **Verus/Creusot/Prusti**, **Witness/seed**.

Further reading: *Property-Based Testing with PropEr, Erlang, and Elixir* (Hébert), *How to Break Software* / *Lessons Learned in Software Testing* (Kaner, Bach, Pettichord), the `proptest`, `cargo-fuzz`, `loom`, `kani`, `turmoil`, `insta`, `criterion`, and `cargo-mutants` books/docs; the TLA+ video course by Leslie Lamport; *Software Engineering at Google* testing chapters; and the FoundationDB/TigerBeetle deterministic-simulation writeups. Direct links are in the curated [Reference Library](../../RUST_REFERENCES.md).
