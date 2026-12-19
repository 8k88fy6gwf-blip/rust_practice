# Rust Interview Questions & Answers

60+ questions grouped by topic. Click a question to reveal the answer. Practice answering **out loud first**, then check.

## Ownership, borrowing, lifetimes

<details><summary>1. What are Rust's three ownership rules?</summary>
Each value has exactly one owner; when the owner goes out of scope the value is dropped; ownership can be moved or temporarily borrowed. These rules guarantee no double-free, use-after-free, or dangling references in safe code.
</details>

<details><summary>2. What is the difference between a move and a copy?</summary>
A move transfers ownership and invalidates the source variable; a copy duplicates bits and leaves the source usable. `Copy` is implemented for trivially copyable types (integers, floats, bool, char, shared references, tuples/arrays of Copy). `String`/`Vec` are not Copy because duplicating their buffer pointer would cause double-free.
</details>

<details><summary>3. State the borrow-checker rules for references.</summary>
At any time, either any number of shared references `&T` OR exactly one mutable reference `&mut T`, never both; references must always be valid (no dangling). These prevent data races and iterator invalidation at compile time.
</details>

<details><summary>4. How do you mutate two parts of a slice/struct at once?</summary>
For slices: `split_at_mut`, `split_first_mut`, `chunks_mut`. For structs: separate field borrows are allowed by the borrow checker, or destructure `let Foo { a, b } = &mut foo;`. For collections: indices/`get_many_mut`/`split_at_mut` or interior mutability if runtime checks are acceptable.
</details>

<details><summary>5. What is lifetime elision and when do you need explicit lifetimes?</summary>
Elision rules automatically assign lifetimes: each input reference gets one; a single input reference's lifetime is assigned to the output; with `&self`/`&mut self` the output gets self's lifetime. Explicit annotations are needed when there are multiple input references and ambiguity about the output's lifetime, or in structs holding references.
</details>

<details><summary>6. What does `'static` mean? Is `T: 'static` the same as "lives forever"?</summary>
`&'static T` is a reference valid for the entire program (string literals, leaked memory). A bound `T: 'static` means `T` contains no non-static references (it is owned/self-contained), not that a value must live forever. `tokio::spawn` requires `'static` futures because they may outlive the spawning function.
</details>

<details><summary>7. Why can't you return a reference to a local variable?</summary>
The local is dropped when the function returns, so the reference would dangle. Return an owned value instead, borrow from an input, or return a static/leaked value. The borrow checker's lifetime rules reject it.
</details>

<details><summary>8. Why is this invalid: `let r = &vec![1,2,3][0];`?</summary>
The temporary `Vec` is dropped at the end of the statement, so `r` would dangle. Bind the vector to a variable first (`let v = vec![...]; let r = &v[0];`). Temporary lifetime extension applies only to direct `let x = &temp;` cases under rules, not to method/index projections through temporaries.
</details>

<details><summary>9. What is Non-Lexical Lifetimes (NLL)?</summary>
A borrow's lifetime ends at its last use rather than at the end of the lexical block. This allows patterns like mutably borrowing, using it, then sharing the same variable afterward once the borrow is dead.
</details>

<details><summary>10. When does Drop run and in what order?</summary>
When an owner goes out of scope (or is dropped explicitly/overwritten). Locals drop in reverse declaration order; struct fields drop in declaration order; moved values drop in the function that owns them at the end. `std::mem::forget`/leaks skip Drop; `Rc` cycles never drop.
</details>

<details><summary>11. Why can't you mutate a Vec while iterating over it?</summary>
Iteration holds a borrow of the Vec (shared for `.iter()`, mutable for `.iter_mut()`), and `push`/`remove` needs a mutable borrow (or would invalidate iterators via reallocation). Compile-time borrow rules prevent it. Collect indices/values first or use `retain`/drain/entry patterns.
</details>

<details><summary>12. What is the difference between `&String` and `&str`?</summary>
`&str` is a string slice (pointer + length to UTF-8 bytes) and is the idiomatic borrowed string type; `&String` coerces (deref) to `&str` in many contexts. APIs should accept `&str` (or `impl AsRef<str>`) for flexibility, avoiding tying callers to `String` ownership.
</details>

## Traits, generics, types

<details><summary>13. What is monomorphization?</summary>
Rust compiles a separate specialized copy of generic code for each concrete type used. This enables static dispatch and inlining (zero-cost abstraction) at the cost of binary size/compile time. `dyn Trait` instead uses vtables and runtime dispatch.
</details>

<details><summary>14. Generic `T: Trait` vs `dyn Trait`: pros and cons?</summary>
Generics/static dispatch: faster (inlinable), no vtable, but one monomorphized copy per type, larger code, and homogeneous collections only unless wrapped in an enum/trait object. `dyn Trait`: one implementation path, supports heterogeneous collections/smaller code/compile time, but indirect calls, no inlining (generally) and object-safety restrictions.
</details>

<details><summary>15. What makes a trait object-safe?</summary>
Methods must be callable without knowing the concrete type: no generic methods, no methods returning `Self` by value (without `Self: Sized`), no associated constants without bounds, no static methods without `Self: Sized`. Methods can take `&self`/`&mut self`/`Box<Self>`/`Pin` and use associated types with concrete bindings (`dyn Iterator<Item=u8>`).
</details>

<details><summary>16. Explain the orphan rule and coherence.</summary>
You may implement a trait for a type if the trait is local to your crate or the type is local (roughly; `impl<T> ForeignTrait for LocalType`). Coherence prevents overlapping impls that would make method resolution ambiguous across crates. Newtype `struct Wrapper<T>(T)` lets you implement foreign traits for foreign types.
</details>

<details><summary>17. Associated types vs generic type parameters on traits?</summary>
Associated type (`trait Iterator { type Item; }`) means one implementation per type chooses a single Item; usage is `T::Item` without specifying. Generic parameter (`trait Add<Rhs>`) allows multiple implementations for different RHS types (e.g., `Add<i32>` and `Add<i64>`). Associated types improve ergonomics when the type is determined by the trait/impl.
</details>

<details><summary>18. What is `impl Trait` in argument vs return position?</summary>
In argument position it is sugar for an anonymous generic parameter (static dispatch, caller chooses the concrete type, one type per call). In return position it is an opaque concrete type (function returns one hidden type implementing the trait, e.g., an iterator chain or closure); it differs from `dyn Trait` because the exact type is known at compile time and no allocation/vtable is required.
</details>

<details><summary>19. Explain `Display` vs `Debug`, and `PartialEq` vs `Eq`, `PartialOrd` vs `Ord`.</summary>
`Display` is user-facing formatting (`{}`), requires implementing `fmt`; `Debug` is developer-facing (`{:?}`), derivable. `PartialEq` is symmetric partial equivalence (floats fail reflexivity on NaN); `Eq` is full equivalence (marker). `PartialOrd` is partial ordering; `Ord` is total order consistent with Eq (needed for BTreeMap/BTreeSet/BinaryHeap). Violating consistency can break collections.
</details>

<details><summary>20. When do you implement `From` vs `TryFrom` vs `Into`?</summary>
`From<T> for U` is an infallible conversion; `TryFrom` returns `Result` for fallible conversions; implement `From` and get `Into` for free via blanket impl (don't implement both manually). `From` also powers `?` error conversion. Use `AsRef`/`Borrow` for cheap borrowing conversions (e.g., `AsRef<Path>`, `Borrow<str>` for map lookup).
</details>

<details><summary>21. Why does `BinaryHeap` need `Ord` and how do you get a min-heap?</summary>
A max-heap needs a total order (`Ord`) to maintain heap property; inconsistent `Ord`/`Eq` leads to wrong behavior. For min-heap wrap keys in `std::cmp::Reverse<T>` (or implement custom `Ord` reversing comparison). No decrease-key: use lazy duplicates and skip stale entries.
</details>

<details><summary>22. What are blanket impls and when can they cause trouble?</summary>
`impl<T: Display> MyTrait for T` applies to all T satisfying bounds. Powerful for extension traits (like `ToString` for all `Display`), but can cause coherence conflicts with downstream/local impls and make inference ambiguous; avoid for public foreign traits/types unless carefully bounded.
</details>

## Smart pointers & interior mutability

<details><summary>23. `Box<T>`, `Rc<T>`, `Arc<T>` differences?</summary>
`Box`: single owner, heap allocation, cheap move, used for recursive types and trait objects; `Rc`: single-threaded shared ownership via non-atomic refcount; `Arc`: thread-safe shared ownership via atomic refcount. `Rc`/`Arc` are immutable (need interior mutability to mutate); cycles leak unless broken with `Weak`.
</details>

<details><summary>24. `Cell<T>` vs `RefCell<T>`?</summary>
Both give interior mutability for single-threaded use. `Cell<T>` only works for `Copy` types (or `Option<T>`/`take`/`replace`) and copies values in/out; it never hands out references, almost no runtime overhead, cannot panic. `RefCell<T>` tracks borrows at runtime and gives `Ref`/`RefMut` guards; allows non-Copy data and mutable borrows, panics (or `try_borrow*` returns Err) if aliasing rules violated at runtime.
</details>

<details><summary>25. What is `UnsafeCell<T>` and when do you need it?</summary>
The language's only legal way to get interior mutability; `Cell`, `RefCell`, `Mutex`, atomics and `UnsafeCell<T>` use it under the hood. Safe Rust restricts `&T` to immutable data; `UnsafeCell<T>` opts out for a type, shifting aliasing/synchronization obligations to unsafe code (e.g., custom pools, FFI structures). Used in sort-bench's worker pool.
</details>

<details><summary>26. How do you break `Rc`/`Arc` reference cycles?</summary>
Store a `Weak<T>` (non-owning handle) in a back-edge/parent pointer; `Weak::upgrade()` returns `Option<Rc/Arc>`; `drop`/break cycles manually. `Rc` uses strong + weak counts; cycles of strong references never reach zero and leak.
</details>

<details><summary>27. What is `Cow<'a, T>` and when would you use it?</summary>
Clone-on-write: either `Borrowed(&'a T)` or `Owned(T)`. Return `Cow<str>` from functions that usually can borrow input but sometimes must allocate/transform; avoids allocations on the fast path while accepting owned/borrowed inputs via `Into<Cow<str>>`.
</details>

<details><summary>28. What problem does `Pin` solve? Why is `&mut T` sometimes moved?</summary>
Rust assumes values can be moved when accessed via `&mut T` (e.g., `mem::swap`). Self-referential types (like async futures holding references across `.await`) break if moved after polling because their internal references would dangle. `Pin<P>` guarantees the pointee won't move until dropped (for `!Unpin` types). Async blocks are `!Unpin` and are pinned by executors.
</details>

<details><summary>29. Why is `Rc<RefCell<T>>` popular but often slow?</summary>
It enables shared mutable graphs without borrow-checker friction, but each clone increments a non-atomic count, `RefCell` checks borrow flags at runtime and panics on conflicts, nodes are scattered on the heap (poor cache locality), and it's not `Send`. Arena `Vec<Node>` + indices is faster and avoids cycles; `Rc<RefCell>` is common for tree/graph tutorials and some APIs.
</details>

<details><summary>30. What is the `Deref` trait and how does deref coercion work?</summary>
`Deref` lets a type act like another (`Box<T>` → `T`, `String` → `str`, `Arc<T>` → `T`, custom smart pointers). Method calls and coercions automatically deref through chains (e.g., `&String` to `&str`, `&Box<T>` to `&T`). Rust does not have inheritance; avoid abusing `Deref` for it because it surprises API users (e.g., `DerefMut` on wrappers exposes mutating methods).
</details>

## Errors & panics

<details><summary>31. How does the `?` operator work?</summary>
It unwraps `Ok`/`Some`, or for `Err`/`None` returns early with `From::from(err)` applied. This enables ergonomic propagation and error conversion across `Result`/`Option` functions; the function's return type must implement `Try` (standard `Result`/`Option`/control flow). Main can return `Result<(), Box<dyn Error>>`.
</details>

<details><summary>32. When to use `Option`, `Result`, panic, or `unwrap`?</summary>
`Option`: optional/absent value. `Result`: recoverable failure with context (I/O, parsing, validation). `panic!`/`unwrap`: programming bugs/invariant violations where continuing is unsafe (tests, prototypes, impossible branches). Avoid panicking on user input in libraries/services. Debug builds panic on integer overflow; release wraps silently — use checked/wider arithmetic.
</details>

<details><summary>33. How do you design error types for libraries vs applications?</summary>
Libraries: explicit typed enums implementing `std::error::Error` + `Display` + `From` conversions, no `unwrap` on user inputs, allow callers to match variants, `#[non_exhaustive]` for future growth. Applications: may use `anyhow::Error`/`Box<dyn Error>` for context-rich aggregation, or a top-level enum converting to typed failures; `thiserror` automates library error boilerplate.
</details>

<details><summary>34. What is `Error::source()` and error chaining?</summary>
`source()` returns the underlying cause; used for printing chains (`{:#}` with anyhow, or manual loops via `source`). Implementing `source` and `From` enables propagation preserving root cause. `dyn Error` trait objects have `'static` default lifetime unless written `dyn Error + 'a`.
</details>

<details><summary>35. What happens when a thread panics? What is poisoning?</summary>
Default panic unwinds the stack running destructors; in a thread, `JoinHandle::join` returns `Err(Box<dyn Any>)`. A `Mutex`/`RwLock` panicking while held becomes poisoned; subsequent `lock()` returns `Err` (can recover via `into_inner`). `panic=abort` terminates instantly (no unwinding/destructors). Panics must not cross FFI boundaries (UB).
</details>

## Iterators & closures

<details><summary>36. Why are iterator chains "zero-cost abstractions"?</summary>
Adapters return monomorphized wrapper structs whose `next` calls inline and optimize into a tight loop equivalent to hand-written code. No heap allocation/virtual dispatch unless you box/collect. Returning `impl Iterator` exposes the concrete type invisibly.
</details>

<details><summary>37. Explain `Fn`, `FnMut`, `FnOnce` and closure capture modes.</summary>
Closures capture by shared reference (callable multiple times → `Fn`), mutable reference (needs `&mut self` → `FnMut`), or by value (can consume captures → `FnOnce`). Hierarchy: `Fn: FnMut: FnOnce`. `move` forces capture by value, needed for threads/`'static`; a variable can still be captured by value and borrowed inside. Returning closures requires boxing or `impl Fn` if no captures by generic types issue.
</details>

<details><summary>38. What is the difference between `for x in v`, `for x in &v`, `for x in &mut v`?</summary>
`in v` moves the collection and yields owned values via `IntoIterator for Vec<T>`. `&v` iterates shared references (`&T`, `v` stays usable), `&mut v` yields `&mut T` for in-place mutation. `iter()`, `iter_mut()`, `into_iter()` are explicit equivalents.
</details>

<details><summary>39. How do you write a custom iterator, and what trait methods are optional?</summary>
Implement `Iterator` with `type Item` and `fn next(&mut self) -> Option<Self::Item>`. Optional: `size_hint`, `fold`, `nth`, `last`; marker traits `DoubleEndedIterator`, `ExactSizeIterator`, `FusedIterator` improve ergonomics/performance when true. Returning an iterator from a function: `impl Iterator<Item=...> + 'a`.
</details>

<details><summary>40. What is the difference between `collect::<Vec<_>>()` and `Vec::from_iter(...)`?</summary>
`FromIterator` is the trait behind `collect`; both are equivalent. `collect` can target many types (`Vec`, `HashSet`, `String`, `Result<Vec<_>, E>` which short-circuits on Err, `Option<...>`). Use turbofish or type annotation for inference.
</details>

## Concurrency

<details><summary>41. Explain `Send` and `Sync`.</summary>
`Send`: values can be transferred across threads. `Sync`: shared references `&T` can be shared across threads (T: Sync ⇔ &T: Send). Most types are auto-derived if fields qualify; `Rc`, raw pointers are not Send/Sync; `Cell`/`RefCell` are Send but not Sync; `Mutex<T>` is Sync if `T: Send`; `Arc<T>` is Send+Sync if T: Send+Sync. Unsafe manual impls require proving thread safety.
</details>

<details><summary>42. What is the difference between `Mutex` and `RwLock`? When to use which?</summary>
`Mutex`: exclusive access, one lock mode, simpler/faster for writes or short critical sections. `RwLock`: multiple concurrent readers or one writer, better for read-heavy workloads with long reads; risk writer starvation and higher overhead. Both poison on panic unless handled; `std` locks are not async-aware.
</details>

<details><summary>43. Why must `Condvar::wait` be called in a `while` loop?</summary>
Spurious wakeups are permitted; other threads may consume the notification before you reacquire the lock (notify doesn't guarantee lock). Pattern: lock, `while !condition { guard = cv.wait(guard)?; }`, then act while holding lock. Use separate condvars for not-empty/not-full to avoid waking wrong waiters.
</details>

<details><summary>44. How does `std::thread::scope` differ from `thread::spawn`?</summary>
`spawn` requires `'static` closures/return values (thread may outlive caller), returns `JoinHandle<T>` with `Result` from join. `scope` guarantees all scoped threads finish before returning, so they can borrow local non-`'static` data (e.g., slices); panics propagate at scope exit; no need for `Arc` for shared borrows.
</details>

<details><summary>45. Explain atomic memory orderings (`Relaxed`, `Acquire`, `Release`, `SeqCst`).</summary>
`Relaxed`: atomicity/coherence only, no ordering with other memory. `Release` on a store publishes prior writes; `Acquire` on a load synchronizes-with a release store it reads, making those writes visible; together they establish happens-before for data publication. `AcqRel` for read-modify-write both. `SeqCst` adds a single global total order (strongest, easiest to reason about, more expensive). Atomics prevent data races but non-atomic shared data still needs synchronization edges.
</details>

<details><summary>46. How can a data race happen in Rust, and how is it prevented?</summary>
Safe Rust prevents data races at compile time via ownership, `Send`/`Sync`, and forbidding shared mutable aliasing; `Mutex`/atomics allow controlled sharing. Data races can occur in `unsafe` code (manual `UnsafeCell`/static mut without synchronization) or FFI; undefined behavior. Also note logic races (non-atomic check-then-act) are still possible with atomics/locks if protocol wrong.
</details>

<details><summary>47. What is false sharing and how do you avoid it?</summary>
Two threads writing different data on the same cache line cause cache-coherence ping-pong and slowdowns. Pad per-thread data to cache-line size (64B) or separate allocations; `#[repr(align(64))]`; batch/reduce atomic frequency. Common in hot counters/flags.
</details>

<details><summary>48. What is `Arc<Mutex<T>>` and what are common pitfalls?</summary>
Shared ownership + mutual exclusion for cross-thread mutable state. Pitfalls: holding the lock too long or across `.await` (future becomes `!Send`; deadlocks), lock ordering deadlocks, poisoning on panic, contention from cloning Arcs/globals, using `Arc<Mutex<Vec<_>>>` where channels or scoped parallel chunks are simpler, and `Rc<RefCell>` accidentally used across threads (not compile).
</details>

<details><summary>49. How do you pass work between threads safely without shared memory?</summary>
Channels: `std::sync::mpsc` (multi-producer, single-consumer), `sync_channel` for bounded backpressure; move owned `Send` messages; drop all `Sender`s to end `Receiver` iteration. For request/response/MPMC use crossbeam-channel or Tokio channels. Channels avoid shared mutable state and lock contention.
</details>

## Async / Tokio

<details><summary>50. What is a `Future` in Rust and how does polling work?</summary>
A trait with `poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Output>`; lazy state machine that returns `Ready(value)` or `Pending` and registers the `Waker` for notification. Executors call poll repeatedly; `async`/`await` compiles to state machines implementing Future; nothing runs until polled. Rust std has no runtime/executor.
</details>

<details><summary>51. Why does async need `Pin`?</summary>
Futures are compiler-generated state machines that may hold references to local variables across `.await`, becoming self-referential. Moving them after polling would invalidate internal references. `Pin<&mut F>` guarantees the future stays put; futures are `!Unpin` when self-referential.
</details>

<details><summary>52. What is the difference between concurrency and parallelism? Does async give parallelism?</summary>
Concurrency = multiple tasks making progress/interleaved; parallelism = simultaneous execution on multiple cores. Async is primarily concurrency for I/O-bound tasks on a small thread pool (single-threaded executor possible); CPU-bound parallelism needs multiple threads/rayon/spawn_blocking. Async doesn't make CPU work faster, it avoids blocking threads during waits.
</details>

<details><summary>53. Why must you avoid blocking inside async functions? What do you use instead?</summary>
Blocking calls (std::thread::sleep, blocking I/O, long CPU loops) stall an executor worker thread, starving other tasks. Use async equivalents (`tokio::time::sleep`, async I/O), `tokio::task::spawn_blocking` for unavoidable blocking/CPU work, `yield_now().await` for cooperative yielding/chunking, or dedicated thread pools.
</details>

<details><summary>54. Why can't a `std::sync::MutexGuard` be held across `.await`? What are options?</summary>
MutexGuard is `!Send`, so a future holding it across an await point becomes non-Send and cannot be sent on multi-thread Tokio; also holding a lock while waiting is a deadlock risk. Scope the lock so it drops before `.await`, or use `tokio::sync::Mutex` (async-aware, returns Send guards but slower and not reentrant).
</details>

<details><summary>55. If a `tokio::spawn` task panics, what happens? How do you observe errors?</summary>
The panic unwinds inside the task (if panic=unwind); `JoinHandle.await` returns `Result<T, JoinError>` where `JoinError` is cancelled or panic; the panic is not propagated into the parent unless awaited/handled. `spawn_blocking` panics likewise produce JoinError. Runtime does not crash for a single task panic (with default panic hook printing).
</details>

<details><summary>56. Explain `select!` and cancellation in Tokio.</summary>
`tokio::select!` polls multiple futures and runs the branch that completes first (optionally biased), cancelling the others by dropping them. Dropping a future cancels it at an await point; cancellation safety matters (a future may lose partially completed work); use `CancellationToken`/channels for structured shutdown. Timeouts are `tokio::time::timeout`.
</details>

## Unsafe, FFI, cargo, general

<details><summary>57. When is `unsafe` needed, and what is its contract?</summary>
Needed for raw pointer deref/arithmetic, calling unsafe functions, implementing unsafe traits (`Send`/`Sync`), `UnsafeCell` mutation, `static mut`, unions, `transmute`. It doesn't bypass borrow checking. The programmer must uphold memory-safety invariants (valid pointers/alignment/initialization, no aliasing violations, synchronization); breaking them is UB even if tests pass. Keep blocks small/documented and verify with Miri/sanitizers/fuzzing.
</details>

<details><summary>58. What are Rust's aliasing rules for `&T`/`&mut T`/`UnsafeCell`?</summary>
`&T` is shared and immutable (except interior mutability through `UnsafeCell`); `&mut T` is exclusive and mutable; they cannot coexist for the same bytes. Creating overlapping `&mut`/`&` is UB under Rust's aliasing models even if no simultaneous access in source. `UnsafeCell` allows mutation through shared references but synchronization/aliasing obligations become manual.
</details>

<details><summary>59. How do you call C from Rust safely?</summary>
Declare `extern "C"` function signatures (or use bindgen); call inside `unsafe` with validated pointers/strings (`CString`, `CStr`), `#[repr(C)]` for shared structs/enums, same allocator for free, check return values, avoid unwinding across FFI (`catch_unwind` or `panic=abort`), document thread-safety. See sort-bench's FFI to `mmap`, pthreads, `malloc`.
</details>

<details><summary>60. What is soundness vs safety? Give an unsafe API unsoundness example.</summary>
A function is safe if calling it cannot cause UB under its documented preconditions; an unsafe function can cause UB if preconditions violated, but must still be sound (if called correctly, no UB). A safe function exposing UB for some safe inputs is unsound (e.g., returning a slice from freed memory, wrong lifetime, `Vec::from_raw_parts` with wrong capacity/len, invalid `Send`/`Sync` impl, `transmute` invalid bool). Soundness is an API-level property.
</details>

<details><summary>61. What does `Cargo.toml`/Cargo workspace add for real projects?</summary>
Dependency management with semver + `Cargo.lock`, profiles (release LTO/codegen-units/panic), features/conditional compilation, workspace for multi-crate projects sharing versions/target, integration tests/examples/benches, docs generation, publishing metadata. `cargo check` for fast feedback, `clippy` lints, `fmt` formatting.
</details>

<details><summary>62. Name common Rust performance traps.</summary>
Unnecessary `.clone()`/`String` in loops, using `HashMap` for small dense integer domains, `format!` in hot loops, `Rc<RefCell>` graphs, bounds-checked indexing in tight loops, excessive `Box<dyn Trait>` in hot paths, holding locks/atomics contended, `unwrap` in hot paths (panic paths bloat code), forgetting `--release` (debug builds have overflow/bounds checks), and microbenchmarks eliminated by dead-code optimization. Measure with criterion/perf and inspect asm.
</details>

<details><summary>63. What are Rust editions and why do they exist?</summary>
Editions (2015, 2018, 2021, 2024) allow opt-in breaking language changes (e.g., `async` keywords, module path/`dyn` rules, disjoint capture in closures) while crates of different editions interoperate in one dependency graph. Edition is per-crate in `Cargo.toml`, compiler supports all editions.
</details>

<details><summary>64. How do you write idiomatic public APIs? Name several guidelines.</summary>
Accept `&str`/`&[T]`/`impl AsRef<Path>`/`impl Into<String>` (flexible inputs), return `impl Iterator`/`Result` instead of concrete/panic; use newtypes for domain IDs/units; enums to make invalid states unrepresentable; implement common traits; document panics/errors/safety invariants with `# Panics`, `# Errors`, `# Safety`; `#[non_exhaustive]` on public structs/enums; avoid leaking internal types; provide `From`/`TryFrom` conversions; keep unsafe encapsulated behind sound safe wrappers; add examples/doc tests.
</details>

<details><summary>65. What is the difference between `Result`-returning main, `Box<dyn Error>`, and `anyhow`/`thiserror`?</summary>
`fn main() -> Result<(), E>` exits non-zero and prints Debug of E. `Box<dyn Error>` erases error type for quick applications; `anyhow` gives dynamic error with context/backtrace for apps; `thiserror` derives typed error enums for libraries. Libraries should expose typed errors; binaries can aggregate with context.
</details>
