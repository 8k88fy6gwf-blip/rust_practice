# Errors, Resources & RAII: Writing Robust Rust

Robust Rust comes from two habits: making failure explicit in the type system, and making cleanup automatic through ownership. `Option` and `Result` model absence and failure without exceptions; `?` makes propagation ergonomic; `Drop` guarantees cleanup on every exit path, including unwinding. This primer shows how to design errors that callers can act on and resource guards that cannot leak.

---

## 1. Option: Absence Is a Value

`Option<T>` is `Some(T)` or `None`. It replaces null pointers and sentinel values, and the compiler forces you to handle `None` before using the inner value.

```rust
fn find_user(users: &[(&str, u32)], name: &str) -> Option<u32> {
    users.iter().find(|(n, _)| *n == name).map(|(_, id)| *id)
}
```

Idioms:

- `Option::map` transforms the inner value; `and_then` chains fallible lookups; `or_else` provides a fallback lazily; `ok_or`/`ok_or_else` convert to `Result`.
- `if let Some(x) = opt`, `let Some(x) = opt else { return; };`, and `opt?` (in functions returning `Option`) keep code flat.
- `?` on an `Option` propagates `None` early; combine with `Option::transpose` when you have `Option<Result<T, E>>`.
- Avoid `unwrap()` on values that can legitimately be absent. `unwrap_or`, `unwrap_or_default`, `unwrap_or_else`, and `expect("why this cannot fail")` document intent.

```rust
fn parse_port(s: Option<&str>) -> Result<u16, String> {
    let s = s.ok_or("missing port")?;
    s.parse::<u16>().map_err(|e| format!("invalid port {s:?}: {e}"))
}
```

## 2. Result, the `?` Operator, and Error Conversion

`Result<T, E>` is `Ok(T)` or `Err(E)`. `?` on a `Result` unwraps `Ok`, returns `Err` early, and applies `From::from` to the error if needed. This is why `impl From<io::Error> for MyError` makes `?` work across error types.

```rust
use std::fs;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    Parse { line: usize, source: ParseIntError },
    MissingKey(String),
}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self { ConfigError::Io(e) }
}

#[derive(Debug)]
struct Config { port: u16, workers: usize }

fn load_config(path: &str) -> Result<Config, ConfigError> {
    let text = fs::read_to_string(path)?; // io::Error converts via From
    let mut port = None;
    let mut workers = None;
    for (idx, line) in text.lines().enumerate() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "port" => {
                port = Some(value.trim().parse().map_err(|source| ConfigError::Parse {
                    line: idx + 1, source,
                })?);
            }
            "workers" => {
                workers = Some(value.trim().parse().map_err(|source| ConfigError::Parse {
                    line: idx + 1, source,
                })?);
            }
            _ => {}
        }
    }
    Ok(Config {
        port: port.ok_or_else(|| ConfigError::MissingKey("port".into()))?,
        workers: workers.unwrap_or(4),
    })
}
```

### Designing Error Types

| Context | Recommended shape |
| :--- | :--- |
| Library API | Concrete `enum` implementing `std::error::Error`, `Display`, `Debug`; variants expose causes |
| Application binary | `Box<dyn Error + Send + Sync>` or `anyhow::Error` for context-rich reporting |
| Recoverable condition in a loop | Return `Result` per item, or collect `Vec<Result<T, E>>` |
| Programmer bug / broken invariant | `panic!`, `assert!`, `debug_assert!`, `unreachable!` |
| Optional lookup | `Option<T>` |

Implement `Display` for humans and `Error::source` for error chains:

```rust
use std::fmt;

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "cannot read config: {e}"),
            ConfigError::Parse { line, source } => write!(f, "parse error on line {line}: {source}"),
            ConfigError::MissingKey(k) => write!(f, "missing required key `{k}`"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::Parse { source, .. } => Some(source),
            ConfigError::MissingKey(_) => None,
        }
    }
}
```

Callers can now `match` on variants to recover (e.g. retry on `Io`), print the chain with `{:#}` in `anyhow` or a loop over `source()`, and convert other errors into yours with `From` or `map_err`.

### Panics vs Results

Panics unwind the stack by default (or abort if `panic = "abort"`). Use them for:

- violated internal invariants (`assert!(len <= capacity)`),
- out-of-bounds indexing, integer overflow in debug builds, explicit `unwrap` on "impossible" cases,
- tests (`assert_eq!`) and examples.

Do **not** use panics for expected I/O errors, invalid user input, or anything a caller can reasonably handle. In FFI, panics must not cross the boundary: catch with `std::panic::catch_unwind` or compile with `panic = "abort"`.

## 3. Ownership, Drop, and RAII

**RAII** (Resource Acquisition Is Initialization) ties resource lifetime to a value's scope. When the guard drops — at the end of the block, on early `return`, on `?`, or during unwinding — its `Drop` impl runs and releases the resource.

```rust
use std::fs::File;
use std::io::{BufWriter, Write};

fn write_report(path: &str, rows: &[u64]) -> std::io::Result<()> {
    let file = File::create(path)?;           // opened
    let mut out = BufWriter::new(file);       // buffered
    for row in rows {
        writeln!(out, "{row}")?;              // ? can return early...
    }
    out.flush()?;                             // ...and `out` (and file) still close via Drop
    Ok(())
}
```

Custom guards make this explicit:

```rust
struct LogGuard<'a> { name: &'a str }
impl Drop for LogGuard<'_> {
    fn drop(&mut self) { eprintln!("[exit] {}", self.name); }
}

fn scoped() {
    let _guard = LogGuard { name: "scoped" };
    // even if this returns early or panics (unwinding), the message prints
}
```

`std::sync::MutexGuard`, `RwLockReadGuard`, `File`, `BufWriter`, `TcpStream`, and `tempfile::NamedTempFile` are all RAII types. When designing your own, remember:

- `Drop::drop(&mut self)` runs once, unless you `mem::forget` or leak via `Rc` cycles; forgetting is safe but leaks.
- A type that implements `Drop` cannot be `Copy`.
- Fields are dropped in declaration order after `drop` returns; you cannot move out of `self` in `Drop` without `Option::take` or `ManuallyDrop`.
- `std::mem::drop(value)` is just a function that takes ownership and lets it go out of scope immediately.
- `ManuallyDrop<T>` prevents automatic drop when you need to control it (FFI, volatile, union fields).

### Drop Order and Partial Moves

```rust
struct Pair(String, String);
let p = Pair("a".into(), "b".into());
let first = p.0;     // partial move: p.0 is moved, p.1 remains
println!("{}", p.1); // still usable
// p as a whole is no longer usable; p.1 drops at end of scope.
```

If a type implements `Drop`, you cannot partially move out of it. Store fields in `Option<T>` and `take()` them if you need to.

## 4. Resource Patterns

### The Guard Pattern

A guard borrows a resource for a scope and restores state on drop:

```rust
struct Reset<'a> { flag: &'a std::sync::atomic::AtomicBool }
impl Drop for Reset<'_> {
    fn drop(&mut self) { self.flag.store(false, std::sync::atomic::Ordering::Release); }
}

fn critical(flag: &std::sync::atomic::AtomicBool, f: impl FnOnce()) {
    flag.store(true, std::sync::atomic::Ordering::Release);
    let _reset = Reset { flag };
    f();
}
```

### `#[must_use]` and Linear Types

Mark guards and results `#[must_use]` so `let _ = lock.lock();` warns that the guard is dropped immediately. Rust has no true linear types, but `#[must_use]` plus ownership goes a long way.

### Defer-Style Cleanup

For C-style cleanup ordering, nest scopes or use a `ScopeGuard` closure crate (`scopeguard`, `defer`). Prefer explicit RAII structs when the cleanup is reused.

### Poisoning and Panic Safety

`std::sync::Mutex` poisons on panic while locked; the next `lock()` returns `Err(PoisonError)` whose `into_inner()` recovers the data. Decide deliberately: propagate the poison, recover the inner value, or replace the mutex. Data structures must remain consistent if a panic can occur mid-mutation; use `Vec::push`-style operations that maintain invariants before panicking, or clone-and-swap.

## 5. Errors in Practice

### `try`-Blocks and `?` in Closures

`?` works in any function returning `Option`/`Result`/`ControlFlow`. Inside closures, `?` requires the closure return type to be explicit and compatible:

```rust
let parsed: Result<Vec<u32>, _> = ["1", "2", "x"].iter()
    .map(|s| s.parse::<u32>())
    .collect();
assert!(parsed.is_err());
```

`collect` into `Result<Vec<T>, E>` stops at the first error; `partition` can separate successes and failures if you need all results.

### Context Without Losing Causes

Libraries should preserve the underlying error (`source()`), not flatten it to a string. Applications should add context (file path, operation, line number) at the boundary where the user sees the message.

```rust
fn read_number(path: &str) -> Result<i64, ConfigError> {
    let text = std::fs::read_to_string(path)?;
    text.trim().parse().map_err(|source| ConfigError::Parse { line: 1, source })
}
```

### Testing Error Paths

- Assert on the specific variant, not just `is_err()`.
- Use `matches!(err, ConfigError::MissingKey(k) if k == "port")`.
- Test cleanup: verify a guard's flag resets after an early return and after a panic (with `catch_unwind`).
- For filesystem errors, use temp dirs and remove permissions or use a nonexistent path.

### Avoid Common Anti-Patterns

- `unwrap()` in library code — use `expect` only for proven invariants, and document why.
- Stringly-typed errors — callers cannot recover or test reliably.
- Catching panics as control flow — panics are for bugs; unwinding may be disabled.
- Ignoring `#[must_use]` results — `let _ = ...` silences warnings but may drop a guard or error.
- Holding locks or file handles across `.await` or long computations — RAII keeps them alive until scope end.

## 6. Checklist

1. Does every fallible operation return `Option` or `Result` with a meaningful error type?
2. Does `?` have `From` conversions wired for cross-layer errors?
3. Is every resource (file, socket, lock, temp file, span) owned by an RAII guard?
4. Are panics reserved for unreachable states, with messages that explain the broken invariant?
5. Do `Drop` impls avoid panicking? (A panic in `Drop` during unwinding aborts.)
6. Are errors tested by variant, and is `source()` preserved for diagnostics?

## Exercises

1. Write a `TempDir`-like guard that creates a directory on construction and removes it on drop, with a `path()` accessor.
2. Implement a `CsvError` enum with variants for I/O, missing columns, and parse failures including line numbers. Write a parser that returns it.
3. Write a function using `catch_unwind` that runs a closure and returns `Result<T, String>` with the panic message.
4. Build a `Mutex<T>`-backed counter whose update method recovers from poisoning and returns a clear error if the invariant (even count) is violated.
5. Refactor a function that uses `.unwrap()` five times into one returning `Result<_, MyError>` with context, then write tests for each failure mode.
6. Implement a guard that increments a counter on creation and decrements on drop, and prove with a test that early returns and `?` still decrement.
