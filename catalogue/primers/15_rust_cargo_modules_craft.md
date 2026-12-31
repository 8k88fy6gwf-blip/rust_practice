# Cargo, Modules & Project Craft: From File to Crate

Rust code scales through clear module boundaries, predictable build configuration, and tests that live next to the behavior they protect. This primer covers modules and visibility, Cargo manifests and workspaces, features and profiles, testing and documentation, linting, and API design habits that make a crate pleasant to use and hard to misuse.

---

## 1. Modules, Files, and Visibility

A crate is a tree of modules. The crate root (`src/lib.rs` or `src/main.rs`) declares modules with `mod`; each module can have its own file or inline block.

```text
src/
  lib.rs          // pub mod lexer; mod parser; pub use parser::Parser;
  lexer.rs        // pub struct Lexer; ...
  parser/
    mod.rs        // pub mod ast; mod cursor; pub use ast::Expr;
    ast.rs
    cursor.rs
  bin/
    mytool.rs     // `cargo run --bin mytool` (auto-discovered under src/bin/)
tests/
  integration.rs  // separate crate, uses only the public API
```

Modern layout (`src/parser.rs` + `src/parser/ast.rs`) is equivalent to `src/parser/mod.rs`; pick one and be consistent. `#[path = "..."]` exists but is rarely the right answer.

### Visibility

| Syntax | Visible to |
| :--- | :--- |
| private (no `pub`) | current module and its descendants |
| `pub(super)` | parent module |
| `pub(in crate::path)` | that ancestor module and descendants |
| `pub(crate)` | anywhere in the current crate |
| `pub` | outside the crate as well |

Guideline: keep items private by default; widen visibility only for the crate's public API. A `pub` function whose signature exposes a private type is a compile error (`private_interfaces` lint) — good, because callers could not name the type.

### Re-exports and Facades

`pub use` flattens internal structure into a stable public surface:

```rust
// src/lib.rs
mod lexer;
mod parser;

pub use lexer::Lexer;
pub use parser::{Parser, ParseError};
```

Callers write `use my_crate::{Parser, ParseError}` rather than reaching into `my_crate::parser::ast::...`. Changing internal modules then does not break users. This is the facade pattern used by `serde`, `tokio`, and the standard library.

### Preludes and `use` Hygiene

Provide a `prelude` module when users need many traits at once (`pub mod prelude { pub use crate::{Parser, Token}; }`). Inside your crate, prefer importing items over glob `use super::*` outside tests. `use` paths are relative to the crate root in 2018+ editions unless prefixed with `crate::`, `self::`, or `super::`.

---

## 2. Cargo Manifest Essentials

```toml
[package]
name = "mytool"
version = "0.2.0"
edition = "2021"            # or 2024 when toolchain supports it
rust-version = "1.75"       # MSRV, enforced by Cargo
license = "MIT OR Apache-2.0"
description = "A small example crate"
repository = "https://github.com/example/mytool"
keywords = ["cli", "parser"]
categories = ["command-line-utilities"]
default-run = "mytool"

[lib]
name = "mytool"
crate-type = ["rlib"]       # add "cdylib"/"staticlib" for FFI/WASM

[[bin]]
name = "mytool"
path = "src/main.rs"

[dependencies]
serde = { version = "1", features = ["derive"] }
thiserror = "1"
# optional dependency behind a feature:
tracing = { version = "0.1", optional = true }

[dev-dependencies]
tempfile = "3"
proptest = "1"

[features]
default = []
tracing = ["dep:tracing"]
```

- `Cargo.lock` pins dependency versions; commit it for binaries and applications. Libraries often commit it too for reproducible CI.
- Semver: `1.2.3` -> compatible `>=1.2.3, <2.0.0`; `0.2.3` -> `>=0.2.3, <0.3.0`. `=1.2.3` pins exactly.
- `[patch]` and `[replace]` override a dependency (e.g., a local fork); use sparingly and document.
- `[profile.release]` tuning: `opt-level = 3`, `lto = "thin"` or `true`, `codegen-units = 1`, `panic = "abort"` (no unwinding, smaller binaries, no catch_unwind), `strip = true`. Use `[profile.bench]` inheriting release. `overflow-checks = true` in release is a reasonable safety trade-off for parsers/crypto.

### Workspaces

A workspace shares one `Cargo.lock`, `target/` directory, and profile settings across crates:

```toml
# root Cargo.toml
[workspace]
members = ["crates/core", "crates/cli", "crates/macros"]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
```

Members inherit with `version.workspace = true`, `serde.workspace = true`. Workspaces make `cargo test --workspace` and shared dependency versions easy, and keep feature unification explicit.

### Build Scripts

`build.rs` runs on the host before compiling the crate. Use it rarely: generating code from schemas, compiling C via `cc`, emitting linker flags or `cargo:rerun-if-changed`. Print directives to stdout and keep the script deterministic. Never put network access or secrets in a build script; sandboxed builds may block it.

---

## 3. Features and Conditional Compilation

Cargo features are additive: enabling a feature must not break existing code or change behavior incompatibly (except adding APIs). Avoid mutually exclusive features where possible; if you need one, document it and add a compile error when both are on.

```toml
[features]
default = ["std"]
std = []
serde = ["dep:serde"]
```

```rust
#![cfg_attr(not(feature = "std"), no_std)]
#[cfg(feature = "serde")]
impl serde::Serialize for MyType { /* ... */ }
```

`#[cfg(...)]` predicates include `feature = "x"`, `target_os = "linux"`, `target_arch = "aarch64"`, `debug_assertions`, `test`, `target_has_atomic = "64"`, `unix`/`windows`. Prefer compile-time cfg over runtime branching for zero-cost specialization, but keep the number of feature combinations tested. `cargo hack --feature-powerset test` or a small CI matrix catches broken combinations; `cargo check --no-default-features` is a must-have CI step for `no_std` crates.

### `cfg` in Tests and Doctests

`#[cfg(test)] mod tests { use super::*; ... }` compiles only under `cargo test`. `#[test]` functions are run in parallel by default (use `-- --test-threads=1` or a serial guard if they share global state). `#[ignore]` marks slow tests; run with `cargo test -- --ignored`. Doctests in `///` comments are compiled and run as separate programs, giving you executable documentation.

---

## 4. Testing Strategy

| Layer | Where | Purpose |
| :--- | :--- | :--- |
| Unit tests | `#[cfg(test)] mod tests` in each module | Private helpers, invariants, edge cases |
| Integration tests | `tests/*.rs` | Public API behavior as an external crate |
| Doctests | `///` examples | Documented usage that actually compiles |
| Property tests | `proptest`/`quickcheck` in tests | Invariants across random inputs |
| Snapshot / golden | `insta` or files | Parser output, serialization formats |
| Benchmarks | `criterion` in `benches/` | Performance regressions |
| Fuzzing | `cargo-fuzz` in `fuzz/` | Panics, UB, parser crashes |
| Miri | `cargo +nightly miri test` | UB in unsafe code |

```rust
/// Parses a decimal integer, rejecting empty strings.
///
/// ```
/// use mytool::parse_dec;
/// assert_eq!(parse_dec("42").unwrap(), 42);
/// assert!(parse_dec("").is_err());
/// ```
pub fn parse_dec(s: &str) -> Result<i64, std::num::ParseIntError> {
    if s.is_empty() { return "".parse(); }
    s.parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_numbers() {
        assert_eq!(parse_dec("0").unwrap(), 0);
        assert_eq!(parse_dec("-7").unwrap(), -7);
    }

    #[test]
    fn rejects_empty() {
        assert!(parse_dec("").is_err());
    }
}
```

Test the error variant and message, not just `is_err()`. For async code, use `#[tokio::test]`; for concurrent invariants, run with `loom` under `cfg(loom)`. For deterministic tests, inject a clock or RNG rather than reading global state.

### Assertions That Explain Failures

`assert_eq!(actual, expected, "user {id} should have role {role}")` gives context at 2 a.m. Prefer `assert_eq!` over `assert!(a == b)` so the macro prints both sides. In tests, `unwrap()` is fine; `expect("context")` is better. Use `matches!` for enum variants: `assert!(matches!(err, ParseError::Unexpected { .. }))`.

---

## 5. Documentation and Lints

- Crate-level `//!` docs should explain what the crate does, a minimal example, and feature flags. Module/item `///` docs explain *why* and show usage.
- `#![warn(missing_docs)]` for libraries; `#![deny(unsafe_op_in_unsafe_fn)]` and `#![warn(clippy::pedantic)]` (selectively allow noisy lints) are common quality gates.
- `cargo doc --no-deps --open` renders docs; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` runs in CI to catch broken intra-doc links.
- `cargo fmt` for formatting, `cargo clippy --all-targets --all-features -- -D warnings` for lints.
- Add `#[must_use]` to pure functions/constructors and `#[non_exhaustive]` to public enums/structs that may grow (callers must add a wildcard arm / use `..`).
- `#[deprecated(since = "0.2.0", note = "use new_api")]` communicates migration.

### API Design Habits

- Accept the most general borrowed input: `&str`, `&[T]`, `impl AsRef<Path>`, `impl IntoIterator<Item = T>`.
- Return the most specific owned or borrowed output; avoid exposing internal smart pointers (`Rc`, `RefCell`) unless part of the contract.
- Validate at construction: a `NonEmpty<T>`, `Email`, or `Port` type means later functions take a validated value and cannot fail for that reason.
- Use newtypes for units and IDs.
- Make illegal states unrepresentable with enums; avoid boolean parameter soup (`fn connect(host, port, tls: bool, retry: bool, ...)` -> a `ConnectOptions` builder).
- Keep public error types `#[non_exhaustive]` so adding a variant is not a breaking change; implement `Display` + `Error::source`.
- `#[inline]` on small hot cross-crate functions (or let thin LTO do it); avoid overusing `#[inline(always)]`.

---

## 6. Dependency Hygiene and Supply Chain

- Keep dependencies minimal and audited: `cargo tree -d` (duplicates), `cargo deny check` (licenses/advisories/sources), `cargo audit` (RUSTSEC advisories), `cargo outdated` (minor/major updates).
- Prefer well-maintained crates with clear licenses; check transitive dependencies. `default-features = false` where possible for smaller dependency graphs.
- Pin versions in `Cargo.lock`; update deliberately and read changelogs. Use `cargo update -p crate --precise x.y.z` to widen/narrow.
- Do not run untrusted `build.rs` scripts from unreviewed crates.
- Keep MSRV (`rust-version`) honest; CI should test the stated MSRV and stable.

---

## 7. Project Layout Recipes

**Binary CLI:** `src/main.rs` is a thin wrapper around `src/lib.rs` (or `src/cli.rs`); parse args with `clap` or a small manual parser; return `Result<(), Box<dyn Error>>` from `main` or use `fn run() -> Result<(), E>` and `main` prints the error. Exit codes matter: 0 success, non-zero failure with message on stderr.

**Library:** `src/lib.rs` facade, internal modules, `tests/` integration tests, `examples/` runnable demos (`cargo run --example demo`), `benches/`, README doctest. Run `cargo package --list` to see exactly what ships (use `[package] include/exclude`).

**Workspace:** `crates/core` (no I/O), `crates/cli` (thin binary), `crates/macros` (proc-macro, separate crate type), `xtask` for custom automation (`cargo xtask ci`). Keep core `no_std`-friendly where practical.

**WebAssembly:** `crate-type = ["cdylib", "rlib"]`, `wasm-bindgen` for JS interop or a hand-written `extern "C"` ABI like the rust_practice web core; `wasm-opt`/`wasm-pack` for size; test native logic separately from the wasm boundary.

---

## 8. Exercises

1. Split a 500-line single-file program into modules with a public facade, private submodules, and at least one `pub(crate)` helper. Verify external callers cannot reach private items via a compile-fail test.
2. Create a workspace with a `no_std` core crate, a CLI crate, and a proc-macro crate; make `cargo test --workspace` pass and `cargo check --no-default-features` pass for core.
3. Add two Cargo features (`serde`, `parallel`) that are additive and independently testable; run tests for all four feature combinations.
4. Write a module with one `unsafe` function, Miri tests, and a `#![deny(unsafe_op_in_unsafe_fn)]` attribute; document the safety contract.
5. Turn a fragile `assert!(x == y)` test suite into table-driven tests with `assert_eq!` messages and add property tests for a parser.
6. Add a doctest to every public function in a small library and make `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.
7. Run `cargo tree -d`, `cargo deny check`, and `cargo clippy --all-targets --all-features -- -D warnings` on a project; fix or justify every warning.
