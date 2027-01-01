# Testing, Fuzzing & Verification — Active Recall Q&A Bank

Test design, property-based testing, fuzzing, concurrency/simulation, benchmarks, mutation testing, formal methods, and CI hygiene. Use with primer 28.

<details><summary>Describe the testing pyramid and the cost curve behind it.</summary>
The pyramid has many fast, isolated unit tests (pure functions, no I/O), fewer integration tests (real components with in-process fakes or containers), and a thin layer of end-to-end tests for critical user journeys. Bugs found earlier are cheaper to fix; tests should assert observable behavior and invariants rather than implementation details, and remain deterministic, isolated (no shared state/network/clock), and fast enough to run on every commit. Flaky tests are worse than no tests and must be fixed or quarantined with an owner.
</details>

<details><summary>Compare test doubles: fakes, stubs, mocks, and spies. Why prefer fakes?</summary>
Stubs return canned values; mocks verify expected interactions/calls; spies record calls for assertions; fakes are working lightweight implementations of an interface (in-memory repository, fake clock, fake object store). Fakes let you test behavior through real flows without encoding assumptions about exact call sequences, so refactoring does not break tests and fewer integration bugs hide. Use mocks sparingly for protocol boundaries where interactions are the contract; over-mocking leads to tests that pass while the real system is broken.
</details>

<details><summary>How do equivalence partitioning and boundary-value analysis guide test cases?</summary>
Equivalence partitioning groups inputs expected to behave identically (valid email, malformed email, too long) so you test one representative per class instead of every value. Boundary-value analysis targets the edges where off-by-one bugs live: 0, 1, len-1, len, len+1, integer limits, empty/one/multi-byte Unicode, NUL bytes. Combine with decision tables for condition combinations, state-transition coverage for state machines, and explicit testing of error paths, partial writes, timeouts, and cancellation.
</details>

<details><summary>Name five property categories for property-based tests and give an example of each.</summary>
Invariants: `len()` equals iteration count, tree balance, totals conserved. Round-trips: `decode(encode(x)) == x` and canonical re-encoding. Oracle/differential: compare an optimized/SIMD implementation against a simple reference on random inputs. Metamorphic: adding then removing an element restores state, sorting preserves the multiset, extra whitespace parses to the same AST. Idempotence/commutativity: `normalize(normalize(x)) == normalize(x)`, CRDT merge is commutative. Proptest shrinks failures to minimal counterexamples and stores failing seeds in `proptest-regressions/`.
</details>

<details><summary>How does property-based testing with proptest work, and what are its limitations?</summary>
You state properties universally over generated inputs (`proptest! { #[test] fn ... }`), and proptest generates values using strategies (`any`, collections, maps/filters, custom), searches for counterexamples, and shrinks them to small failing cases saved as regression seeds. It finds edge cases humans miss, especially across combinations, but only verifies the properties you state (garbage in, garbage out), and complex generators/oracles can be hard to write. Keep generators biased toward interesting values, bound collection sizes/runtime for CI, and commit regression files.
</details>

<details><summary>When do snapshot/golden and differential testing shine?</summary>
Snapshot tests (`insta`) compare serialized output (diagnostics, ASTs, JSON, rendered reports) against committed snapshots with reviewable diffs — ideal for verbose structured outputs, but normalize timestamps/paths. Golden tests compare input files to expected outputs for parsers/compilers/renderers with an explicit update mode. Differential testing runs two implementations (new vs old, SIMD vs scalar, two libraries, SQLite vs your engine) on the same random/fuzzed inputs and flags discrepancies; where no oracle exists, metamorphic relations stand in.
</details>

<details><summary>How does coverage-guided fuzzing work, and how do you run it for Rust projects?</summary>
A fuzzer mutates seed inputs, runs a harness on each, tracks code coverage, and retains inputs that discover new paths to evolve the corpus. `cargo-fuzz` uses libFuzzer; `afl.rs` wraps AFL++; `arbitrary` converts raw bytes into typed values (derive Arbitrary or custom decode) for structure-aware fuzzing. Rust bugs appear as panics/unwraps, arithmetic overflow (debug), hangs (set timeouts), OOM, and assertion failures; run `cargo fuzz run target -- -max_total_time=60` in CI smoke and longer campaigns scheduled, and save crashes as regression tests. Fuzz decompression, parsers, network codecs, and unsafe boundaries.
</details>

<details><summary>What makes a fuzz target effective, and what extra tools catch deeper bugs?</summary>
Use realistic seeds and structure-aware decoders to reach deep logic; assert invariants and round-trips (not just "no crash"); add differential oracles comparing implementations; bound input sizes and timeouts to avoid hangs; avoid skipping error paths and `unwrap` in the harness. Run fuzz targets under Miri for small inputs or ASan/UBSan (nightly) for unsafe/FFI code to catch UB that does not crash natively. Maintain corpus/regression artifacts in version control and track coverage growth.
</details>

<details><summary>How does loom model-check concurrent Rust, and what does shuttle add?</summary>
Loom substitutes instrumented atomics, mutexes, channels, and thread spawn so tests explore all valid interleavings/weak-memory behaviors within bounds; you gate types behind `cfg(loom)` and write assertions about invariants under all schedules. It is exhaustive within its limits (few threads/operations), ideal for lock-free stacks, queues, and custom synchronization. Shuttle (AWS) is a randomized concurrency checker with better scaling for larger state spaces and runs multiple random schedules; ThreadSanitizer on nightly catches races in unsafe/C/FFI code.
</details>

<details><summary>What is deterministic simulation testing (DST), and how do turmoil/madsim implement it?</summary>
DST runs the whole system on a simulated runtime with a seeded PRNG controlling time, network (delay/loss/duplication/reordering/partitions), disk, and process crashes/restarts. Every run is reproducible from its seed, so failures become deterministic regression tests, and millions of fault schedules can be explored. `turmoil` simulates hosts communicating over a simulated Tokio network (with partitions/drops), `madsim` simulates Tokio services; `tokio::time::pause`/`advance` simulate time in a single process. FoundationDB and TigerBeetle use this approach to find deep distributed bugs.
</details>

<details><summary>What are the key pitfalls to test in async Rust code?</summary>
Cancellation safety: dropping a future at any `.await` (e.g. in `select!` branches or timeouts) must leave state consistent and not lose data; backpressure from bounded channels filling; shutdown/drain behavior; panics in spawned tasks; and time-sensitive logic tested with paused time (`tokio::time::pause`) to avoid sleeps/flakiness. Also test timeouts and retries, concurrent access to shared state (`Arc<Mutex>`), and deterministic seeds for randomness. `tokio::test` with paused time and mock I/O avoids real network sleeps.
</details>

<details><summary>How do you benchmark Rust code responsibly, and which tools help?</summary>
Warm up, run enough iterations for statistical confidence, use `black_box` to prevent dead-code elimination, report distributions (median/p95/p99) not just means, isolate inputs from timing, and benchmark realistic sizes/scaling. Tools: `criterion` (statistical benchmarks with regression detection), `divan` (low overhead, allocation profiling), `iai-callgrind` (deterministic instruction/cache/branch counts via Callgrind, ideal for noisy CI). Keep microbenchmarks out of PR CI; use stored baselines (`critcmp`) and instruction counts for regression gates. Profile with `perf`/flamegraph first to find hotspots before optimizing.
</details>

<details><summary>What does coverage measure, what are its limits, and how does mutation testing complement it?</summary>
Line/branch/region coverage (`cargo llvm-cov`, tarpaulin) shows code executed by tests; low coverage proves untested code, but 100% coverage does not prove assertions are meaningful. Mutation testing (`cargo-mutants`) alters source (operators, return values, branches, calls) and checks whether tests fail; surviving mutants reveal weak or missing assertions. Run mutation testing on critical modules or nightly, treat equivalent mutants as exceptions, and prioritize asserting behavior on boundary/error paths rather than chasing coverage numbers.
</details>

<details><summary>What is TLA+/PlusCal used for, and what are Alloy and P?</summary>
TLA+ is a temporal-logic specification language for concurrent and distributed systems; PlusCal is a pseudocode-like syntax translated to TLA+. You specify state machines, invariants (safety), and temporal properties (liveness), then TLC/Apalache model-check all executions and produce counterexample traces — used to find design bugs in protocols like Raft, Paxos, and cloud services. Alloy models relational/structural designs with bounded instance finding; P is a state-machine language for async systems. They verify designs before code, not the implementation itself.
</details>

<details><summary>What can Kani and Stateright check in Rust, and what are their limits?</summary>
Kani compiles Rust to CBMC and performs bounded model checking, verifying assertions, panics, arithmetic overflow, and UB for all inputs up to a bound; `#[kani::proof]` harnesses can use `kani::any()` and assume preconditions. Stateright model-checks actor/distributed protocols in Rust with an explorer UI, checking safety/liveness over all schedules. Limits: state/input bounds, annotation/abstraction effort, and tool maturity; they complement tests by covering all executions within bounds, while tests cover concrete integration scenarios.
</details>

<details><summary>Compare Rust verification tools: Creusot, Prusti, Verus, Flux, and proof assistants.</summary>
Creusot (Why3/SMT) and Prusti (Viper) verify Rust code annotated with contracts (requires/ensures/invariants) via SMT solvers; Verus embeds specifications and proofs in Rust-like syntax with SMT checks, handling more expressive verification; Flux adds refinement types for value invariants. Proof assistants (Coq, Lean, Isabelle, F*) offer the highest assurance for foundational components (CompCert, seL4, HACL*) at high effort. Use formal verification for small, critical cores (crypto, unsafe data structures, protocol state machines) and connect to the rest with tests.
</details>

<details><summary>What does a healthy CI testing pipeline include for a Rust workspace?</summary>
Formatting (`cargo fmt --check`), lints (`cargo clippy -- -D warnings`), unit/integration/doc tests (`cargo nextest run --workspace --all-features`), feature/no-default-features and MSRV/cross-platform matrices, doc checks, dependency policy (`cargo deny check`), security audit (`cargo audit`), docs/fuzz smoke scheduled runs, benchmark/instruction-count checks, and coverage artifacts. Cache dependencies, split jobs, keep PR feedback fast, push long fuzzing/mutation/nightly tasks to schedules, and make failures visible with logs. Commit lockfiles for binaries, pin toolchains, and avoid network in tests.
</details>

<details><summary>How do you handle flaky tests and post-incident regressions?</summary>
Fix flakiness at the root cause: injected clocks/timezones/locales, deterministic RNG seeds, no shared state or fixed ports, isolated temp directories, async timeouts via paused time, and sequential setup where needed. Detect flakiness with rerun reports and quarantine with an owner and expiry rather than silently retrying. Every production incident or fixed bug should add a regression test that fails before the fix and passes after; keep the smallest reproducer from fuzzing/proptest/simulation in the suite.
</details>

<details><summary>When should you use unit tests, property tests, fuzzing, simulation, or formal verification?</summary>
Quick invariants and public API contracts → example/unit tests plus doc tests. Algebraic invariants and broad input coverage → property-based tests. Untrusted/hostile input and parsers → coverage-guided fuzzing with arbitrary and differential oracles. Concurrency → loom/shuttle model checking; distributed protocols → deterministic simulation (turmoil/madsim) and TLA+ design models. High-assurance kernels/crypto → Kani/Verus/Prusti or proof assistants. Layer evidence: cheap tests run always, expensive tools run in CI/scheduled jobs, and bugs found by any tool become regression tests.
</details>

<details><summary>What is consumer-driven contract testing, and when is it better than end-to-end tests?</summary>
Consumer-driven contract testing (e.g. Pact) records the requests/responses a consumer expects from a provider as a versioned contract, then verifies the provider against all published contracts in CI. It catches API mismatches (renamed fields, changed status codes, missing headers) without spinning up every service together, making feedback fast and failures local to the breaking change. It complements a small set of end-to-end smoke tests for critical flows; it does not replace testing a service's internal behavior or real network/infrastructure failures, and contracts must be kept up to date and versioned.
</details>
