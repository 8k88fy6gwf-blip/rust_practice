# Rust Language Guide for Technical Interviews

This guide teaches the Rust concepts interviewers actually ask about, with runnable examples in `src/` and drills in `QUESTIONS.md` / `EXERCISES.md`.

---

## 1. Ownership, Borrowing, Lifetimes

### 1.1 Ownership rules

1. Each value has a single **owner**.
2. When the owner goes out of scope, the value is dropped.
3. Ownership can be **moved** (transfer) or **borrowed** (reference).

```rust
let s = String::from("hi");
let t = s;            // move: `s` is no longer usable
// println!("{s}");   // compile error: borrow of moved value
```

Types that implement `Copy` (integers, floats, `bool`, `char`, shared references, tuples/arrays of Copy) are copied instead of moved. `Clone` is explicit (`s.clone()`).

**Interview trap:** "Why is `s` invalid after `let t = s` but `i32` isn't?" — `String` owns heap memory; copying the pointer would double-free. Rust prevents aliasing ownership at compile time; `Copy` types are trivially bit-copyable.

### 1.2 Borrowing rules

- Any number of shared references `&T` **or** exactly one mutable reference `&mut T` — never both at once.
- References are always valid (no dangling) because lifetimes are checked.

```rust
let mut v = vec![1, 2, 3];
let r = &v[0];
// v.push(4); // error: cannot borrow `v` as mutable while `r` is alive
println!("{r}");
```

**Split mutable borrows** safely with `split_at_mut` / `split_first_mut` / pattern matching / iterators:

```rust
let (left, right) = slice.split_at_mut(mid);
```

**Interior mutability** (`Cell`, `RefCell`, `Mutex`, atomics) moves the aliasing check to runtime or hardware, allowing mutation through `&T` when needed.

### 1.3 Lifetimes

Lifetimes are generic parameters describing how long references live; the borrow checker uses them to reject dangling references. Most lifetimes are elided.

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

- Elision rules: each input reference gets a lifetime; one input → output gets it; multiple inputs with `&self`/`&mut self` → output tied to `self`.
- `'static` means "valid for the whole program" (string literals, leaked data). It does **not** mean "must live forever" when appearing as a bound like `T: 'static` (that means `T` contains no non-static references).
- Structs holding references need lifetime annotations: `struct Parser<'a> { input: &'a str }`.
- `'a` outlives `'b` bounds (`'a: 'b`) appear in generic APIs.

**Self-referential structs** (a struct holding a reference to its own field) are hard; solutions are `Pin`/`Box::leak`/indices instead of references, or self-referential libraries (`ouroboros`). Async blocks are self-referential state machines — that's why `Pin` exists.

### 1.4 NLL, temporaries, and common errors

- **Non-Lexical Lifetimes:** a borrow ends at its last use, not end of block.
- Temporary values dropped at end of statement: `let r = &vec![1,2,3][0];` fails because the `Vec` temporary drops; bind the Vec first.
- Iterator invalidation: you cannot mutate a `Vec`/`HashMap` while holding an iterator/borrow into it; collect indices or values first, or use `entry`.
- `return &local` never compiles; return owned value or take input reference.

### 1.5 Drop, RAII, drop order

- `Drop` runs when owner goes out of scope; variables drop in reverse declaration order; struct fields drop in declaration order; values moved into functions drop there.
- RAII powers `File`, `MutexGuard`, `Vec`; implement `Drop` for resource cleanup (but avoid panics in `Drop`).
- `std::mem::forget`, `ManuallyDrop`, `Box::leak`, `Rc` cycles leak memory (no GC).

**Interview questions covered in `QUESTIONS.md`:** move vs copy, borrow rules, `&mut` aliasing, lifetime elision, `'static`, return local ref, iterator invalidations, `Drop` order, `Rc` cycles.

---

## 2. Types, Generics, Traits

### 2.1 Generics and monomorphization

```rust
fn largest<T: PartialOrd + Copy>(slice: &[T]) -> T { ... }
```

Rust monomorphizes generics: a specialized copy per concrete type at compile time → zero runtime overhead, larger binary/code size. Bounds (traits) declare required capabilities. `where` clauses improve readability. Associated types (`Iterator::Item`) tie a trait to one type per impl; generic type parameters allow multiple impls per trait for a type.

### 2.2 Traits, static vs dynamic dispatch

```rust
trait Shape { fn area(&self) -> f64; }

fn total_generic<T: Shape>(s: &[T]) -> f64 { ... }      // static dispatch, inlined
fn total_dyn(s: &[Box<dyn Shape>]) -> f64 { ... }        // dynamic dispatch, vtable
```

- **Static dispatch** (`impl Trait` / generic) — inlined, faster per call, larger code, cannot hold heterogeneous values in one `Vec`.
- **Dynamic dispatch** (`dyn Trait`) — heterogeneous collections, vtable pointer per value, not inlined; object-safe traits only (no generic methods, no `Self: Sized` returns by value, no associated constants without bounds).
- **Object safety:** methods must be dispatchable without knowing concrete type: no generic methods; no `Self` by value (unless `where Self: Sized`); no static methods without `Self: Sized`.
- **Trait coherence/orphan rules:** you can implement a trait for a type if the trait or the type is local to your crate (prevents conflicting impls). Newtype wrapper `struct Wrapper<T>(T)` lets you implement foreign traits for foreign types.
- **Blanket impls:** `impl<T: Display> MyTrait for T` — powerful, can conflict with other impls.
- **Default methods** can call required methods and be overridden.
- **`impl Trait`:** argument position = anonymous generic; return position = opaque concrete type (single concrete type per function), enables returning iterators/closures without naming types. Difference from `dyn Trait`: compile-time known type.
- **Supertraits/associated types:** `trait Add { type Output; }`; `trait Foo: Bar + Clone`.
- **Derives:** `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default`; derive requirements (all fields implement). Implement `Ord` carefully: must be consistent with `Eq` and `PartialOrd`, total order; `BinaryHeap` uses `Ord`.

### 2.3 Common std traits interviewers expect

- `Display` (`{}`) vs `Debug` (`{:?}`/`{:#?}`); `ToString` auto via Display.
- `From`/`Into` (infallible conversion), `TryFrom`/`TryInto` (fallible), `AsRef`/`Borrow`.
- `PartialEq`/`Eq` (floats only `PartialEq` because NaN), `PartialOrd`/`Ord`.
- `Hash` + `Eq` for HashMap keys; `Borrow` for lookup by borrowed type (`String` → `&str`).
- `Iterator`/`IntoIterator`; `FromIterator`/`Extend`.
- `Deref`/`DerefMut` (smart pointers, coercion); avoid overusing for inheritance emulation.
- `Index`/`IndexMut`; `Default`; `Clone`/`Copy`; `Drop`; `Send`/`Sync`; `Fn`/`FnMut`/`FnOnce`.
- **Sealed traits** pattern for non-exhaustive public traits; **marker traits**.

**Interview traps:** difference generic vs `dyn`; why trait object needs `dyn`; object safety; orphan rule; `Display` for errors; `Ord` total ordering; `Eq` vs `PartialEq`.

See `src/traits.rs`.

---

## 3. Smart Pointers & Interior Mutability

| Type | Purpose | Thread-safe? | Key notes |
|---|---|---|---|
| `Box<T>` | Owned heap allocation, recursive types, `dyn Trait` | if `T: Send/Sync` | single owner, cheap move, `Box<dyn Error>` |
| `Rc<T>` | Shared ownership (single thread) | No | non-atomic refcount; `clone` increments; cycles leak |
| `Arc<T>` | Shared ownership (threads) | Yes | atomic refcount; `Arc<Mutex<T>>` pattern |
| `Weak<T>` | Non-owning handle breaking cycles | same | `upgrade()` returns `Option<Rc/Arc>` |
| `Cell<T>` | Interior mutability for `Copy` types | No | `get`/`set`/`replace`/`take`; no borrows returned |
| `RefCell<T>` | Runtime-checked borrowing via `&self` | No | `borrow`/`borrow_mut`, panics on violation (or `try_*`) |
| `OnceCell`/`OnceLock` | Lazy one-time init | `OnceLock` yes | `get_or_init`; statics |
| `Mutex<T>`/`RwLock<T>` | Locking interior mutability | Yes | poisoning on panic; guard RAII |
| `Cow<'a, T>` | Clone-on-write borrow or own | depending | avoid allocations in APIs |
| `Pin<P>` | Prevents moving pointee | — | async futures, self-referential types |

### Patterns & pitfalls

- `Rc<RefCell<T>>` common for mutable shared graph/tree; runtime borrow panics if overlapping `borrow_mut` or holding `Ref` across recursion; cycles require `Weak`; overhead and non-Send.
- **Arena indices** (`Vec<Node>` + `usize` links) are faster/simpler for linked lists/LRU/LFU; no per-node allocation or borrow conflicts (see `sort-bench` and `leetcode` LFU/AllOne solutions).
- `Arc<Mutex<T>>` works across threads; lock granularity matters; avoid holding a `MutexGuard` across `.await` in async code (not `Send`, and holds lock while awaiting).
- `Arc::make_mut` / `Rc::make_mut` copy-on-write when other handles exist.
- `Deref` coercion: `Box<T>`/`Arc<T>`/`String` act like `T`/`str`; method resolution can surprise.
- `Pin`: once pinned, `!Unpin` values cannot move; `Box::pin`, `std::pin::pin!`; async state machines are `!Unpin` when self-referential.

See `src/smart_pointers.rs`.

---

## 4. Error Handling

- `Option<T>`: absence, no error detail; combinators (`map`, `and_then`, `ok_or`, `?` in `Option` functions).
- `Result<T, E>`: recoverable errors; `Err` must be handled or propagated (`?`).
- `?` operator: calls `From::from` to convert error types then early-returns `Err`. Works in functions returning `Result`/`Option` (and `Try` types). In `main` can return `Result<(), Box<dyn Error>>`.
- **Custom error enums** with `Display` + `Error` + `From` conversions; `thiserror` automates (derive); `anyhow` for application-level dynamic context (not for library APIs).
- **Panics:** `panic!`, `unwrap`, `expect`, slice out-of-bounds, overflow in debug. Panics unwind by default (unless `panic=abort`); unwinding across FFI is UB. Use `unwrap` only when invariant guaranteed; prefer `expect("reason")` in tests/examples; avoid in libraries for user-input errors.
- **`Error::source`** chains causes; `Box<dyn Error + Send + Sync>` across threads; `std::io::ErrorKind` matching.
- **Result combinators:** `map_err`, `and_then`, `unwrap_or`, `unwrap_or_else`, `ok`, `transpose`, `collect::<Result<Vec<_>,_>>()`.
- Don't use exceptions for control flow; Rust has none (except panic/unwind).

Interview questions: `?` mechanics, `From` conversions, `Option` vs `Result`, `unwrap` vs `expect`, error design in libraries vs binaries, error trait object lifetimes, panic safety/unwind vs abort. See `src/errors.rs`.

---

## 5. Iterators & Closures

### 5.1 Iterators

- `IntoIterator` (`for` desugars), `Iterator` (`next`), `Iterator::Item`.
- Adapters are lazy: `map`, `filter`, `filter_map`, `flat_map`, `flatten`, `scan`, `take`, `take_while`, `skip`, `zip`, `chain`, `enumerate`, `peekable`, `rev`, `step_by`, `inspect`, `cycle`.
- Consumers: `collect`, `sum`, `product`, `fold`, `reduce`, `any`/`all`, `find`, `position`, `count`, `min`/`max`/`min_by_key`, `for_each`, `try_fold`, `partition`, `unzip`, `last`, `nth`.
- **Zero-cost abstraction:** adapter chains inline into a loop (LLVM); iterating `&Vec` with `for x in &v` avoids bounds checks and is as fast or faster than manual indexing.
- `collect` target inference; `Vec::from_iter`, `String` from `char`s, `Result` collect short-circuits errors.
- **Custom iterators:** implement `Iterator`; `size_hint` matters for allocation; `DoubleEndedIterator`, `ExactSizeIterator`, `FusedIterator` for extra guarantees. Returning iterators from functions: use `impl Iterator<Item = ...> + 'a` (opaque type) rather than boxing unless heterogeneous.
- `IntoIterator` variations: `for x in v` moves; `for x in &v` yields `&T`; `for x in &mut v` yields `&mut T`; `iter()`/`iter_mut()`/`into_iter()`.
- **Borrowing iterators:** can't mutate collection while iterating; collect or use indices.

### 5.2 Closures

- Closure types are anonymous, unique per expression; capture modes: `Fn` (shared borrow), `FnMut` (mutable borrow), `FnOnce` (move/consume).
- `move` closure forces taking ownership of captured variables (useful for threads; required for `'static` spawn). `Copy` variables are copied into closure unless borrowed.
- `impl Fn`, generic bounds; returning closures requires `impl Fn(...) -> ...` or `Box<dyn Fn(...)>`.
- `Fn` traits hierarchy: every `Fn` is `FnMut` is `FnOnce`.
- Higher-ranked trait bounds (`for<'a> Fn(&'a str) -> ...`) often inferred for closures taking references.
- `async move` blocks capture similarly.

See `src/iterators.rs`.

---

## 6. Concurrency

### 6.1 Threads

- `std::thread::spawn` requires `'static` closure + `Send` return; `JoinHandle::join` returns `Result` (`Err` on panic); `thread::Builder` for names/stack size.
- `std::thread::scope` (Rust 1.63) allows borrowing non-`'static` data; threads joined before scope returns; panics propagate.
- **`Send`** = type safe to move to another thread; **`Sync`** = `&T` safe to share across threads (equivalently `T: Sync` iff `&T: Send`). Raw pointers are neither; `Rc` is neither; `Arc` is `Send+Sync` if `T: Send+Sync`; `Cell`/`RefCell` are `Send` (if T) but not `Sync`; `Mutex<T>: Sync` if `T: Send`.
- `compile error: Rc<...> cannot be sent between threads safely` → use `Arc` or scope.

### 6.2 Shared state & synchronization

- **`Mutex<T>`:** locks, data inside; `lock()` returns `LockResult<MutexGuard<T>>`; poisoning if a thread panics holding lock. Guard implements `Deref`/`DerefMut`; RAII unlock. Common pattern `Arc<Mutex<Vec<T>>>`.
- **`RwLock<T>`:** many readers or one writer; possible writer starvation; async-aware lock needed in async code.
- **`Condvar`:** wait/notify with a `MutexGuard`; always wait in a `while` loop against spurious wakeups; two condvars for bounded buffers (not-empty/not-full). See `src/concurrency.rs`.
- **Channels:** `std::sync::mpsc::{channel, sync_channel, Sender, Receiver}`; multiple producers (clone Sender), single consumer; drop all senders to end iteration; `sync_channel` bounded. Crossbeam/Tokio channels add MPMC/async.
- **Atomics:** `AtomicUsize`, `AtomicBool`, etc.; orderings `Relaxed`, `Acquire`, `Release`, `AcqRel`, `SeqCst`. `Relaxed` for counters, `Acquire/Release` for publishing data (see `sort-bench/RUST_TECHNIQUES.md` epoch barrier), `SeqCst` when in doubt/correctness critical.
- **False sharing:** padding (`#[repr(align(64))]`) separate per-thread data.
- **Deadlocks:** inconsistent lock ordering; holding lock across blocking/await; nested locks. `try_lock`/timeouts for diagnostics.
- **Scoped/parallel patterns:** split input with `chunks`, output with `chunks_mut`/`split_at_mut`; read-only input needs `T: Sync`; result `R: Send`. See `parallel_map` in `src/concurrency.rs`.

See `src/concurrency.rs`.

---

## 7. Async/Await and Tokio

### 7.1 Futures model

- `async fn`/`async {}` returns an anonymous type implementing `Future<Output = T>` (a lazy state machine; nothing runs until polled).
- `Future::poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T>`: `Ready(v)` or `Pending`. When pending, the future registers the `Waker` so an executor can re-poll it when progress is possible.
- `Pin` guarantees a `!Unpin` future won't move between polls (self-references across `.await`).
- `async`/`await` desugars nested state machines; `.await` yields `Pending` up the chain when inner future is pending.
- Executors drive futures: `block_on` for tests; Tokio's runtime uses worker threads + epoll/kqueue reactor + timer wheel. **No built-in runtime in std.**
- A manually implemented future and `block_on` executor are in `src/async_mini.rs`.

### 7.2 Tokio essentials (interview-ready)

- `#[tokio::main]` expands to runtime builder + `block_on`. Runtimes: `current_thread` vs `multi_thread` (worker threads).
- `tokio::spawn` requires `Future + Send + 'static` (multi-thread); `tokio::task::spawn_local` avoids Send with `LocalSet`.
- **Never block** a runtime worker: `std::thread::sleep`, blocking I/O, CPU-heavy work → `tokio::task::spawn_blocking` or `yield_now`/chunking.
- Async primitives: `tokio::sync::{Mutex, RwLock, mpsc, oneshot, broadcast, watch, Semaphore, Notify}`. `std::sync::Mutex` is fine if you don't hold the guard across `.await`.
- **Holding `MutexGuard` across `.await`** makes the future `!Send` (guard not Send); use Tokio mutex or scope lock.
- `tokio::select!` multiplexes futures, cancellation via dropping futures (`CancellationToken` in tokio-util); timeouts `tokio::time::timeout`; sleeps.
- `TcpListener::bind().await`, `listener.accept().await`, split streams (`into_split`) for concurrent read/write, buffered reads `BufReader`/`AsyncBufReadExt`, writes `AsyncWriteExt`.
- Graceful shutdown: watch channel / Ctrl-C signal; drain tasks.
- Error handling: `Result` with `?` in async; `JoinError` from spawned tasks (panic/cancel).
- Ecosystem: `serde`/`serde_json` for formats, `axum`/`actix` for web, `tracing` for observability, `reqwest` for HTTP clients.

See [`../projects/tokio-service`](../projects/tokio-service) for a working Tokio TCP JSON-ish key-value service with tests and graceful shutdown.

---

## 8. Unsafe Rust, FFI, Soundness

- `unsafe` unlocks: raw pointer deref/arithmetic, calling unsafe fns, implementing unsafe traits, `UnsafeCell` mutation, `static mut` access, union fields. `unsafe` does **not** disable the borrow checker.
- **Contract:** the programmer upholds memory safety; violations are UB. Keep unsafe blocks small, documented with invariants, tested with Miri/sanitizers/fuzzing.
- **Raw pointers:** `*const T`, `*mut T`; can be null, dangling, unaligned; no automatic lifetime; pointer provenance matters (use `.add` within allocation, `offset_from` same allocation).
- **Aliasing rules:** references (`&T` shared immutable, `&mut T` exclusive) must not overlap/alias mutably; `UnsafeCell<T>` is the only legal source of interior mutability; never create `&mut` while another reference to same data exists (Stacked/Tree Borrows models).
- **`Send`/`Sync`:** unsafe marker traits; manual `unsafe impl Sync for Wrapper(UnsafeCell<...>)` requires synchronization proof (see sort-bench pool).
- **FFI:** `extern "C" { fn ... }` declarations; `#[repr(C)]` structs/enums; `std::ffi::{c_void, CStr, CString, c_char}`; `#[no_mangle] pub extern "C" fn` to export; `unsafe` boundary; never unwind across FFI (catch_unwind or panic=abort); allocate/free with same allocator; null termination for C strings.
- **Soundness vs safety:** safe API that can cause UB from safe code is unsound. Examples: dangling slice from raw parts, wrong lifetimes, invalid `Send` impl, uninitialized reads (`MaybeUninit`), `mem::transmute` layout/size errors, `Vec::set_len` uninitialized elements, transmuting `bool`/enums invalid values.
- **Miri:** `cargo +nightly miri test` detects many UB forms (not all FFI/asm); sanitizers for FFI/native code.
- **Layout/ABI:** `size_of`, `align_of`, `offset_of!`; `repr(C)` vs `repr(Rust)` (no stability guarantees); enums repr.
- **Interior mutability/threading tools:** atomics memory ordering (Acquire/Release/Relaxed), fences; `UnsafeCell`; `Pin`.

See `sort-bench/RUST_TECHNIQUES.md` for real examples: P=8 NEON kernel pointers/padding, `UnsafeCell<PoolShared>` + epoch barrier, `ptr::copy_nonoverlapping`, `transmute` const masks, FFI to `mmap`/pthread affinity.

---

## 9. Cargo, Tooling, Testing, Benchmarking

- **Cargo basics:** `cargo new`, `cargo build --release`, `cargo run`, `cargo test`, `cargo check` (fast typecheck), `cargo fmt`, `cargo clippy`, `cargo doc --open`, `cargo add`, profiles (`[profile.release]` lto/codegen-units/panic), features, optional deps, workspace members, path deps, `Cargo.lock` (commit for binaries, libraries usually too for reproducibility).
- **Crates/modules:** `lib.rs` + `main.rs` patterns, `mod`, `pub`, `pub(crate)`, `use`, re-exports, prelude; `Cargo.toml` metadata; semver/breaking changes; `#[cfg(test)]`, `#[cfg(feature = "...")]`, `#[cfg_attr(...)]`.
- **Testing:** unit tests in modules, integration tests in `tests/`, doc tests (`///` examples run by `cargo test`), `#[should_panic]`, `#[ignore]`, dev-dependencies, property testing (`proptest`), snapshot/golden, coverage (`cargo tarpaulin`/`llvm-cov`), mocking via traits/generics.
- **Debugging/analysis:** `dbg!`, `eprintln!`, `cargo expand`, `cargo tree`, `rustup component add llvm-tools` + `cargo llvm-cov`, `cargo bench` (nightly built-in or criterion), `flamegraph`, `perf`, `valgrind`, Miri, `cargo-audit`/`cargo-deny`, `cargo geiger`/`cargo udeps`, `cargo machete`.
- **Clippy:** idiomatic lints; `#![allow(...)]` with reasons; `clippy::pedantic` optional; `-D warnings` in CI.
- **CI:** build/test on stable (+ MSRV), fmt/clippy, maybe cross-OS matrix; security audit; release builds.
- **Serde/ecosystem (big & small companies):** `serde` derive Serialize/Deserialize, `serde_json`, `toml`; `anyhow`/`thiserror`; `tracing`/`log`; `clap` CLI; `tokio`/`axum`; `reqwest`; `rayon`; know when std suffices (no dependency bloat).
- **Documentation:** rustdoc comments, examples in docs (tested), `#![warn(missing_docs)]`, README.

---

## 10. Performance, Idioms & API Design

- **Zero-cost abstractions:** iterators, generics, newtypes compile away; benchmark, don't assume.
- **Allocations:** `Vec::with_capacity`, reuse buffers, `&str` slices instead of `String`, `Cow`, small `Vec`s vs arrays, avoid `.clone()` in hot loops, `Box<[T]>` to shrink capacity.
- **Bounds checks:** iterators generally eliminate them; `split_at`, `chunks_exact`, `get_unchecked` only after proving safety; avoid indexing in hot loops.
- **HashMap vs BTreeMap vs Vec:** std `HashMap` SipHash (DoS resistant, slower); use arrays/coordinate compression for dense int keys; `BTreeMap` ordered/range; `BinaryHeap` max-heap (`Reverse`).
- **String/UTF-8:** `&str`/`String` UTF-8; `as_bytes` for ASCII; no O(1) char index; avoid `format!` in hot loops (use `write!` into buffer).
- **`#[inline]` hints:** `inline(always)` for tiny hot functions, `inline(never)` for cold/large; watch code bloat (see sort-bench codegen findings).
- **`Box<dyn Trait>` vs generics:** generic static dispatch faster, but code size; trait objects for heterogeneous or to reduce compile time/binary size.
- **API design:** accept `&str`/`&[T]`/`impl AsRef<Path>` rather than `String`/`Vec`/`&String`; return `impl Iterator` instead of `Vec` when possible; use newtypes for units/IDs; make invalid states unrepresentable with enums; prefer `Result` over panic; provide `From` conversions; keep `unsafe` encapsulated behind safe APIs; document invariants/complexity; implement common traits (`Debug`, `Display`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Default`, `FromStr`, `Iterator`); avoid `Deref` abuse; make structs `#[non_exhaustive]` for public APIs; feature flags additive.
- **Concurrency performance:** avoid contention, batch atomics, per-thread data then combine, bounded channels/backpressure, measure.
- **LLVM/codegen awareness:** `-C target-cpu=native`, `codegen-units=1`, `panic=abort` for perf builds; read `objdump`; benchmark with criterion/instant; watch dead-code elimination in microbenchmarks; test release builds for overflow wrapping differences.

---

## Quick cross-language contrast (for interviews that ask "Rust vs C/Python")

| Aspect | Rust | C | Python |
|---|---|---|---|
| Memory management | ownership + RAII, no GC | manual malloc/free | GC/refcount |
| Concurrency safety | compile-time `Send`/`Sync` + borrowck | data races are UB, manual | GIL limits CPU threads; locks manual |
| Null | `Option<T>`, no null | null pointers | `None` everywhere |
| Errors | `Result<T,E>`, no exceptions | errno/return codes | exceptions |
| Generics | monomorphized traits | macros/void* | duck typing |
| Strings | UTF-8 `String`/`&str`, bytes view | byte arrays | Unicode str |
| Performance | C-like without GC, safe abstractions | manual control | interpreter overhead |

---

## Where to practice each topic

- `src/*.rs`: ownership, traits, errors, smart pointers, iterators, concurrency, async mini executor.
- `leetcode/`: algorithms in Rust, HINTS/rust_patterns for borrow/collection patterns.
- `sort-bench/`: raw pointers, NEON intrinsics, atomics/epoch barrier, FFI, `UnsafeCell`, compiler/codegen; `RUST_TECHNIQUES.md` explains every Rust feature used.
- `projects/`: Tokio service and CLI/library project with tests.
