# Rust Hands-On Exercises

Work through these with a timer (20–30 min each) in a scratch file or inside `interview/src` tests. Some are implemented in `src/` — try them yourself before reading that code. Each exercise lists **goal**, **hints**, and **self-check criteria**.

## Ownership & lifetimes

### Exercise 1 — Split and mutate
Write `fn split_even_odd(v: &mut Vec<i32>) -> (Vec<i32>, Vec<i32>)` that partitions in place/using `Vec::retain`/drain while avoiding unnecessary clones. Then write a version that swaps two disjoint `&mut` slices using `split_at_mut`.
- **Hints:** `retain`, `drain`, `split_at_mut`; don't index into `v` while holding iterators.
- **Check:** `cargo test` passes; no `.clone()` of whole vector.

### Exercise 2 — Parse a delimited log line with borrowed data
Write `struct Entry<'a> { level: &'a str, msg: &'a str }` and `fn parse_line<'a>(line: &'a str) -> Option<Entry<'a>>` for `LEVEL|message`. Add unit tests with missing delimiter, empty message, and a lifetime error you intentionally trigger then fix.
- **Hints:** `split_once`, `trim`, `Option::?`; why can't the function return references to temporaries?
- **Check:** tests pass; explain why `Entry` needs `'a`.

### Exercise 3 — Struct with references and mutation split
Define `struct Config<'a> { name: &'a str, values: &'a mut [i32] }` and a method `fn bump(&mut self, i: usize)` that increments `values[i]` without borrowing conflicts. Then refactor to owned `String`/`Vec` where appropriate for a public API.
- **Hints:** `&mut self.values` reborrow; lifetimes on struct fields; when owned data is better (`'static` tasks/threads).

## Traits & generics

### Exercise 4 — Static vs dynamic dispatch
Implement `trait Payment { fn amount(&self) -> u64; fn label(&self) -> String { format!("{}", self.amount()) } }` for `Card(u64)` and `Cash(u64)`. Write one function generic over `T: Payment` and one taking `&[Box<dyn Payment>]`; compare. Add a trait with a generic method and explain why it can't be used as `dyn`.
- **Hints:** object-safety rules; `impl Trait` return; `#[derive(Debug)]`.
- **Check:** both totals correct; heterogeneous vec only works with `Box<dyn Payment>`.

### Exercise 5 — Custom `Ord` for `BinaryHeap`
Create `struct Task { priority: u8, name: String }` and make `BinaryHeap<Task>` pop highest priority, breaking ties by shorter name (then lexicographic). Implement `Ord` consistently with `PartialOrd`/`Eq` and test ordering. Then provide a min-heap using `Reverse` and explain both.
- **Hints:** compare `other.priority.cmp(&self.priority)` for max-heap? Read carefully what BinaryHeap expects; write tests with duplicate priorities.
- **Check:** tie-break deterministic; `Ord`/`PartialOrd` consistent (`partial_cmp` returns `Some(cmp)`).

## Smart pointers & interior mutability

### Exercise 6 — Tree: `Rc<RefCell>` vs arena
Implement a tree with parent pointers and ability to find the root and sum values, first using `Rc<RefCell<Node>>` + `Weak` parent, then using `Vec<Node>` with `Option<usize>` indices. Compare lines/allocation per node and explain borrow panics that can happen in the first version.
- **Hints:** break cycles with `Weak`; clone `Rc` child handles before recursive borrows; arena avoids `RefCell` borrow flags.
- **Check:** root-finding works in both; no memory leak in Rc version (break cycles on drop or use Weak).

### Exercise 7 — Generic thread-safe cache
Implement `struct Cache<K, V> { map: Mutex<HashMap<K, V>>, max: usize }` with `get_or_insert_with(&self, key: K, f: impl FnOnce() -> V) -> V` that evicts an arbitrary/simple entry when over capacity (or use LRU from leetcode). Discuss lock scope: compute `f` outside the lock vs inside; what races/changes?
- **Hints:** avoid holding the MutexGuard across heavy computation; use `entry` or double-checked locking; `Arc<Cache<...>>` for sharing.
- **Check:** concurrent test with scoped threads passes; capacity respected; explain trade-off.

## Errors, iterators, closures

### Exercise 8 — Error enum with `?` and `From`
Write a `fn load_numbers(path: &str) -> Result<Vec<i64>, LoadError>` with `LoadError::Io(std::io::Error)`, `Parse { line: usize, source: ParseIntError }`; implement `Display`, `Error::source`, `From<io::Error>`; parse lines and propagate errors with `?`.
- **Hints:** `std::fs::read_to_string`, `enumerate`, `map_err`, `?`; test invalid line and missing file.
- **Check:** error messages include line numbers; `source()` works.

### Exercise 9 — Lazy iterator pipeline
Implement `fn top_k_words(text: &str, k: usize) -> Vec<(String, usize)>` counting words using iterators (`flat_map`, `filter`, `fold` into HashMap) and returning top-k by count descending, lexicographic ascending on ties. Then write a custom iterator `ChunksExact`-like adapter or `Fibonacci` and test laziness with `take`.
- **Hints:** `split_whitespace`, `HashMap::entry`, `sort_by`, `truncate(k)`; a custom iterator needs `Iterator` impl.
- **Check:** handles punctuation option? define normalization; empty input returns empty; top-k deterministic.

### Exercise 10 — Closure factories and `move`
Write `fn make_counter(start: i32) -> impl FnMut() -> i32`. Then write `fn spawn_adder(v: Vec<i32>) -> impl FnOnce() -> i32 + Send + 'static` using `move`; spawn it on a thread and join.
- **Hints:** `FnMut` captures `start` mutably; `move` closure captures Vec; thread requires `'static + Send`.
- **Check:** counter increments; thread returns sum; explain why `move` is required.

## Concurrency

### Exercise 11 — Bounded queue
Implement a bounded MPMC queue with `Mutex<VecDeque<T>>` + two `Condvar`s (see `src/concurrency.rs`), then stress-test with 4 producers and 4 consumers summing to a known total. Add `try_push`/`try_pop`/`close` semantics or a timeout variant.
- **Hints:** `while` loops against condition and spurious wakeups; notify_one vs notify_all; drop lock before heavy work; careful termination.
- **Check:** no deadlock/hang under repeated runs; assertions on total count.

### Exercise 12 — Parallel map with scoped threads
Implement `parallel_map` over immutable input with output `Vec<R>` using `std::thread::scope`, `chunks` + `chunks_mut`/`split_at_mut`, and generic bounds `T: Sync, R: Send, F: Fn(&T) -> R + Sync`. Benchmark 1 vs 4 threads on a CPU-heavy function and explain scaling limits (Amdahl, memory bandwidth, host contention).
- **Hints:** output initialization with `Option<R>` or split slices; chunk count = threads; avoid shared mutable vector.
- **Check:** matches sequential output; no data races; scaling measured.

### Exercise 13 — Atomics publication protocol
Implement a one-shot "publish data" structure with `UnsafeCell<Option<Vec<i32>>>`, an `AtomicBool` ready flag (Release/Acquire), and a reader that spins until ready then takes data. Add a stress test (or loom-style reasoning) and explain why Relaxed on the flag is a bug.
- **Hints:** `Release` store after write, `Acquire` load before read; `UnsafeCell` for interior mutability; document safety invariant. `thread::scope` to avoid `Arc`.
- **Check:** compiles/tests pass; written explanation of happens-before edges; no data race under TSan (if available).

## Async, unsafe, tooling

### Exercise 14 — Manual future and executor
Implement a `Countdown` future yielding `n` times using `Poll`/`Context`, a `DelayOnce`/`YieldNow` future, and a tiny single-threaded `block_on` executor (see `src/async_mini.rs`). Then write an async function that uses two `.await`s and test with `block_on`.
- **Hints:** `Pin`, `Waker`, `RawWaker` vtable; futures are lazy; poll returns Pending until ready; do not busy-loop if wake flag false (spin-yield is okay for demo).
- **Check:** tests pass; explain why `async` code is a state machine.

### Exercise 15 — A small Tokio program (use `projects/tokio-service`)
Add a `GET /stats` endpoint returning request counts to the Tokio service, or write a standalone Tokio program that reads lines from multiple TCP clients concurrently and broadcasts messages. Include an integration test using `tokio::test` and a `TcpStream` request. Explain tasks vs threads.
- **Hints:** `tokio::spawn`, `TcpListener`, `AsyncReadExt`/`AsyncWriteExt`, `Arc<RwLock<...>>`, `tokio::sync::mpsc`, graceful shutdown via `watch`/Ctrl-C.
- **Check:** `cargo test` passes; no blocking in async tasks; clean shutdown.

### Exercise 16 — Safe wrapper around `unsafe`
Implement `struct FixedBuf<const N: usize> { data: [u8; N], len: usize }` with safe `push(&mut self, b: u8) -> Result<(), ()>`, `as_slice(&self) -> &[u8]`. Write an unsafe `get_unchecked(&self, i: usize) -> u8` API with documented safety contract and tests; discuss why exposing a safe `get_unchecked` would be unsound.
- **Hints:** `MaybeUninit` optional; bounds checks; safety comment `// SAFETY:`; fuzz/test edges.
- **Check:** Miri/UB-free for valid calls; clear invariants documented.

### Exercise 17 — Trait-based API/library design
Turn a small task manager into a library with `trait Storage { fn load(...) -> Result...; fn save(...) }`, a file-backed impl, and a mock in-memory impl for tests. Use generic/`dyn` appropriately, custom error enum, newtype `TaskId`, and doc tests.
- **Hints:** `impl AsRef<Path>` inputs, `thiserror`-style manual error, `std::fs`, `#[cfg(test)]` mocks; keep storage errors typed.
- **Check:** CLI (`projects/task-cli`) or tests pass; API accepts flexible inputs and doesn't panic on bad data.

## Mock interview training

### Exercise 18 — 45-minute mock
Pick one LeetCode Hard from `../leetcode/` (suggested rotation: 146? not present; use 460 LFU, 42, 72, 312, 127, 239, 297, 84, 149, 1192). Do 45 minutes timed:
1. Clarify constraints/edge cases aloud.
2. State brute force and complexity.
3. Improve using a named pattern (refer to HINTS only if stuck after 15 min).
4. Code in Rust in a fresh file with tests.
5. Dry-run on edge cases and analyze time/space.
6. Score with `../leetcode/SCORECARDS.md` (or interview scorecards) and write a post-mortem in `../leetcode/POSTMORTEM.md` template.
- **Check:** solution compiles, tests pass, complexity stated, explain Rust idioms used.
