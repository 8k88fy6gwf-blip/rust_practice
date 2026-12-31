# Cargo & Project Craft — Active Recall Q&A Bank

Modules, Cargo, testing, documentation, lints, features, and API design. Use after reading primer 15.

<details><summary>What is a crate, what is a module, and how do they differ?</summary>
A crate is the unit of compilation and the top-level namespace of Rust (a library `rlib`/`cdylib`, binary, or proc-macro crate), identified by its Cargo package and crate root (`src/lib.rs` or `src/main.rs`). A module is an organizational namespace inside a crate declared with `mod`, which can be inline or in a file; it controls naming and privacy, not compilation units. One package can compile multiple crates (lib + bins + tests + benchmarks + examples).
</details>

<details><summary>What are the visibility options in Rust, and what is the default?</summary>
Private by default (visible to the current module and its descendants). `pub` exposes to external crates (and parent modules), `pub(crate)` anywhere in the crate, `pub(super)` in the parent module, `pub(self)` only current module, and `pub(in path)` within the specified ancestor module. Items in a module are private unless marked; re-export with `pub use` creates a facade.
</details>

<details><summary>Why is a public facade with `pub use` recommended over exposing internal modules?</summary>
`pub use` re-exports selected items at a stable path (e.g., `my_crate::Parser`) so internal module layout (`my_crate::parser::internal::Parser`) can be refactored freely without breaking callers or semver. It documents the intended API surface, simplifies imports, and enables a `prelude` module. Tools like `cargo-public-api` can snapshot the facade.
</details>

<details><summary>What is the difference between a unit test, an integration test, a doc test, and a benchmark?</summary>
Unit tests live in `#[cfg(test)] mod tests` in source files and can access private items. Integration tests under `tests/*.rs` compile as separate crates and may use only the public API. Doc tests are code blocks in `///`/`//!` comments compiled and executed by `cargo test` (good executable examples). Benchmarks (`benches/` with criterion) measure performance; fuzzing and Miri are separate tools.
</details>

<details><summary>What is the difference between `dev-dependencies`, `build-dependencies`, and target-specific dependencies?</summary>
`[dev-dependencies]` are used for tests, examples, and benchmarks, not normal builds. `[build-dependencies]` are for `build.rs` and run on the host (not the target). Target-specific tables like `[target.'cfg(unix)'.dependencies]` and `[target.'cfg(target_arch = "x86_64")'.dependencies]` include dependencies only on matching platforms. Optional dependencies behind features use `dep:name` or implicit features.
</details>

<details><summary>What is a Cargo feature, and what does "features must be additive" mean?</summary>
Features are named compile-time flags in `[features]` that enable conditional code (`#[cfg(feature = "x")]`) and optional dependencies. Additive means enabling a feature must not break or remove existing APIs/behavior for other users of the crate, because features are unified across the dependency graph (if any dependent enables a feature, it is on for everyone). Avoid mutually exclusive features unless clearly documented and enforced.
</details>

<details><summary>What is the difference between `cargo check`, `cargo test`, `cargo build`, and `cargo clippy`?</summary>
`cargo check` type-checks and borrow-checks without code generation (fast). `cargo test` compiles tests/doctests/examples (by default) and runs them. `cargo build` compiles to binaries/rlibs (debug or `--release`). `cargo clippy` runs additional lint analyses (use `--all-targets --all-features -- -D warnings` in CI). `cargo doc` builds documentation and checks intra-doc links.
</details>

<details><summary>What does `Cargo.lock` do, and should it be committed?</summary>
It records the exact resolved versions and checksums of all dependencies, ensuring reproducible builds. Commit it for binaries/applications, workspaces, and often libraries too (for reproducible CI); `cargo` generates/updates it from `Cargo.toml` constraints. Use `cargo update` or `cargo update -p crate --precise x.y.z` deliberately, and run `cargo tree -d`/`cargo deny`/`cargo audit` for dependency hygiene.
</details>

<details><summary>What is a Cargo workspace, and what does it solve?</summary>
A workspace is a set of crates sharing one root `Cargo.toml`, `Cargo.lock`, `target/` directory, and profiles, declared with `[workspace] members = [...]`. It enables unified commands (`cargo test --workspace`), consistent dependency versions via `[workspace.dependencies]`, inheritance (`version.workspace = true`), and faster builds by sharing artifacts. Common with core/cli/macros/xtask layouts.
</details>

<details><summary>What should go in `[profile.release]` and what is the trade-off of `panic = "abort"`?</summary>
Common: `opt-level = 3`, `lto = "thin"` or `"fat"`, `codegen-units = 1` (slower builds, better optimization), `strip = true` (smaller binaries), `overflow-checks = true` for safety-critical parsers. `panic = "abort"` disables unwinding, reduces binary size and enables some optimizations, but breaks `catch_unwind` (panics terminate the process) and cannot be used in `cdylib`/FFI contexts where unwinding handling is needed.
</details>

<details><summary>What are the best practices for documenting a Rust crate?</summary>
Start `src/lib.rs` with `//!` crate-level docs: purpose, quick-start example, feature flags, and main concepts. Use `///` on public items with `# Examples`, `# Errors`, `# Panics`, and `# Safety` sections (for unsafe fns) as appropriate. Enable `#![warn(missing_docs)]`, keep examples compiling as doctests, and enforce `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` in CI to catch broken intra-doc links. Avoid `#[doc(hidden)]` unless truly internal.
</details>

<details><summary>What do `#[must_use]`, `#[non_exhaustive]`, and `#[deprecated]` communicate?</summary>
`#[must_use]` warns when a return value (or type) is ignored — important for Results, guards, and pure functions. `#[non_exhaustive]` prevents downstream code from exhaustively matching an enum or constructing/struct-literal a struct, allowing future variants/fields without semver breakage. `#[deprecated(since, note)]` marks items for migration; use `#[allow(deprecated)]` only locally with justification.
</details>

<details><summary>What is the difference between `assert!`, `debug_assert!`, and returning an error?</summary>
`assert!` always runs and panics on failure; use for invariants that must hold at runtime or in tests. `debug_assert!` compiles away in release unless `debug-assertions` is enabled; use for expensive internal checks. Do not use either for validating untrusted input or expected failures — return `Result` with a typed error. In tests, `assert_eq!`/`assert_ne!` print both values and are preferred over `assert!(a == b)`.
</details>

<details><summary>What is `build.rs` for, and what should it avoid?</summary>
A build script compiles/runs on the host before the crate to generate code, compile C (`cc` crate), probe platform/compiler capabilities, or link libraries. It communicates via stdout `cargo:...` directives (`rerun-if-changed`, `rerun-if-env-changed`, `link-lib`, `rustc-cfg`, `rustc-link-search`). Keep it deterministic, fast, and side-effect-light; avoid network access, secrets, or untracked environment reads (bad for reproducible builds/sandboxing); emit `cargo:rerun-if-changed` or Cargo reruns on any file change.
</details>

<details><summary>How do you accept flexible string/path input in public APIs without over-genericizing?</summary>
Parameters can take `impl AsRef<str>`, `impl AsRef<Path>`, `&str`, or `impl Into<String>` depending on ownership. `AsRef` avoids allocation and accepts `&str`/`String`/`&String`; `Into<String>` allocates for borrowed inputs but stores ownership. Prefer concrete `&str`/`&Path` when the parameter is simple or inference is important; avoid making every parameter generic at the cost of ergonomics and docs.
</details>

<details><summary>What is a builder pattern, and how does a typestate builder improve safety?</summary>
A builder accumulates configuration with consuming `self -> Self` methods and a final `build()` that validates and constructs the target. A typestate builder encodes required fields in type parameters so `build()` is only available once required fields are set, turning missing-field errors into compile-time errors. For runtime validation (range checks, cross-field invariants), return `Result` from `build()`.
</details>

<details><summary>What makes an API "hard to misuse"? Give concrete mechanisms.</summary>
Validate at construction (newtypes with private fields, `NonZero`, `NonEmpty`), make illegal states unrepresentable with enums and typestates, require explicit ownership/borrowing (`&mut` for mutation), use `#[must_use]`, avoid boolean parameters in favor of enums/option structs, return concrete error enums, and keep invariants encapsulated so safe callers cannot violate them. Good names, docs, and examples also reduce misuse.
</details>

<details><summary>Why prefer `NonZeroU32`/`NonEmpty` types over validation inside every function?</summary>
They move validation to the boundary once, eliminate repeated checks and error paths in downstream functions, and let the compiler and optimizer rely on the invariant (niche optimization also shrinks `Option<NonZeroU32>` to 4 bytes). Constructors like `NonZeroU32::new(x)` return `Option`/`Result`, and the rest of the API accepts the validated type.
</details>

<details><summary>What is the difference between `From` and `Into`, and why implement `From`?</summary>
`From<T> for U` defines an infallible conversion; the standard library has a blanket `impl<T, U> Into<U> for T where U: From<T>`, so implementing `From` gives you `Into` (and `?` conversion via `From`) automatically. Implement `From` rather than `Into` directly. Use `TryFrom`/`TryInto` for fallible conversions and implement both directions' `TryFrom` on the target type as coherence allows.
</details>

<details><summary>How do conditional compilation (`cfg`) and target selection work in practice?</summary>
`#[cfg(target_os = "linux")]`, `#[cfg(unix)]`, `#[cfg(target_arch = "x86_64")]`, `#[cfg(feature = "serde")]`, `#[cfg(test)]`, `#[cfg(debug_assertions)]`, `#[cfg(target_has_atomic = "64")]` select code at compile time. Cargo uses `--target`/`--target-dir`, `RUSTFLAGS`, and config files (`.cargo/config.toml`) for flags and linkers. Keep platform code behind small modules with a portable fallback, and test at least Linux + one other target/feature set in CI.
</details>

<details><summary>What are semver pitfalls for Rust libraries?</summary>
Breaking changes include changing public type signatures/bounds, removing items, adding non-exhaustive-less variants/fields, making a trait method non-default or adding one (without default), changing auto-traits (`Send`/`Sync`/`Unpin`) or trait impls, changing generic arity, and changing error types. Adding `#[non_exhaustive]` to future-proof enums/structs helps; hidden blanket impls and feature interactions can also cause breakage. Use `cargo-semver-checks` in CI.
</details>

<details><summary>What is the difference between `#[inline]`, `#[inline(always)]`, and letting LLVM inline?</summary>
`#[inline]` hints cross-crate inlining (needed for small generic or `#[inline]` functions since LLVM cannot see across crate boundaries without LTO); `#[inline(always)]` is a strong hint that can bloat code and increase compile time if overused. Generic and closure code is already monomorphized and inlinable in the caller's crate. Rely on `#[inline]` for small hot public functions and profile before using `always`.
</details>

<details><summary>How should you handle errors in `main` and CLI binaries?</summary>
Use `fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>>` (or `anyhow::Result<()>`, or `ExitCode`) for concise propagation, print human-readable errors with context to stderr, and return a non-zero exit code on failure. Keep business logic in `lib.rs` returning typed error enums; only `main` converts to user-facing messages/exit codes. Consider `clap` for argument parsing and `tracing`/`env_logger` for diagnostics.
</details>

<details><summary>What is `cargo package` and what files should be excluded from published crates?</summary>
`cargo package` builds a `.crate` archive of files tracked/allowed by Cargo; test with `cargo package --list` and `cargo publish --dry-run`. Use `[package] include`/`exclude` and `.gitignore` to exclude large assets, test fixtures, target artifacts, local configs, and secrets. Ensure `README`, `LICENSE`, and examples/doc tests are included and `cargo package` compiles cleanly from the archive.
</details>

<details><summary>What are the trade-offs of `#[derive(Debug, Clone, PartialEq)]` on public types?</summary>
Deriving common traits improves usability (printing, cloning, comparisons, use as map keys) and testing (assert_eq!), but `Debug` output becomes part of the public format (avoid `{:#?}` dependencies), `Clone` may be deep/expensive and signals design intent (maybe use `Rc`/`Arc` or byte slices), and `PartialEq`/`Eq`/`Hash` must be consistent. Derive only what is semantically valid; implement manually otherwise.
</details>

<details><summary>What are compile-fail tests and property tests used for?</summary>
Compile-fail tests (e.g., `trybuild` with `.stderr` snapshots) verify that invalid API use (missing bounds, typestate transitions, private fields) fails to compile as intended. Property tests (`proptest`/`quickcheck`) generate random inputs and check invariants (round-trip parse/format, sort idempotence, container equivalence to std), shrinking failures to minimal cases. Together they complement hand-written unit/integration tests for APIs and parsers.
</details>

<details><summary>What is `no_std` and what do you need to provide for a `no_std` binary/library?</summary>
`#![no_std]` removes the standard library (keeping `core`, and optionally `alloc` via `extern crate alloc` with a global allocator). Libraries can be `no_std` while tests use `std`. A `no_std` binary/firmware additionally needs a `#[panic_handler]`, a linker script/runtime entry point, and often a memory layout (`-C link-arg=-Tmemory.x`), plus platform HAL crates. Use `#[cfg(test)] extern crate std;` so unit tests compile.
</details>

<details><summary>What does `cargo deny` do, and why is it useful in CI?</summary>
It checks dependency graphs against configurable policies: licenses (allow/deny lists), security advisories (RustSec), banned crates, duplicate versions (`cargo tree -d` equivalents), and source registries. It catches supply-chain and legal issues before release and keeps dependencies auditable; combine with `cargo audit` and `cargo outdated` and a pinned `Cargo.lock` (check with `--locked`/`--frozen` in CI).
</details>

<details><summary>How do you organize a crate with both a library and multiple binaries?</summary>
Put core reusable code in `src/lib.rs`, expose a stable public API, and keep `src/main.rs` (or `src/bin/*.rs`) as thin entry points that parse arguments, call the library, and map errors to exit codes. Alternatively define `[[bin]]` entries with paths; they share the library crate. Integration tests test the library; binary tests can use `assert_cmd` to run the built binary.
</details>

<details><summary>What is the difference between `#[cfg(test)]` and `#[test]`?</summary>
`#[cfg(test)]` compiles an item only when running `cargo test` (so test modules/helpers/dev-only imports do not bloat normal builds). `#[test]` marks a function as a test case; it must be non-async (unless using a runtime test macro like `#[tokio::test]`), take no arguments, and return `()` or `Result<(), E>` where `E: Debug`. `#[ignore]` skips by default; `#[should_panic(expected = "...")]` asserts panic behavior.
</details>

<details><summary>What is the difference between `mod foo;` and `#[path = "..."] mod foo;`, and when should inline modules be used?</summary>
`mod foo;` looks for `foo.rs` or `foo/mod.rs` relative to the parent module's directory. `#[path]` overrides the file lookup (rare, for generated/vendored layouts; avoid). Inline `mod foo { ... }` is good for small helper modules, tests (`#[cfg(test)] mod tests`), and platform-gated implementations, keeping related code together without extra files.
</details>

<details><summary>How can you make a hot inner loop verifiably fast without guessing?</summary>
Measure with `criterion`/`divan` (warmup, statistics, `black_box`), inspect assembly (`cargo asm`, Compiler Explorer), profile (`perf`, flamegraph, DHAT for allocations), and compare against a baseline on the same machine. Optimize the bottleneck: reduce allocations/copies, improve data layout (SoA, `Vec` vs `HashMap`), remove bounds checks via iterators/slices, use `#[inline]`, consider SIMD/parallelism, then re-measure to confirm differences exceed noise.
</details>
