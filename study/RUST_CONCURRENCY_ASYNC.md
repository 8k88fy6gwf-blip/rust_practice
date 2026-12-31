# Concurrency & Async — Active Recall Q&A Bank

Threads, `Send`/`Sync`, locks, channels, futures, executors, Tokio, and cancellation. Use after reading primer 13.

<details><summary>What do `Send` and `Sync` mean, and which is auto-derived?</summary>
`Send` means a type can be transferred across threads (ownership moved); `Sync` means a shared reference `&T` can be shared across threads (so `&T` is `Send`). Both are auto traits: the compiler derives them structurally from fields. Types like `Rc<T>` and `RefCell<T>` are `!Send`; raw pointers are `!Send`/`!Sync`; `Mutex<T>` is `Sync` when `T: Send`.
</details>

<details><summary>If `T: Send`, what does that imply about `Mutex<T>` and `Arc<T>`?</summary>
`Mutex<T>` is `Sync` when `T: Send` because only one thread accesses `T` at a time. `Arc<T>` is `Send + Sync` only when `T: Send + Sync`; wrapping a non-thread-safe type in `Arc` does not make it safe to share — `Arc<RefCell<i32>>` is not `Send` and fails to compile across threads.
</details>

<details><summary>Why does `Mutex::lock()` return a `Result<MutexGuard<T>, PoisonError<...>>`?</summary>
If a thread panics while holding the mutex guard, the mutex is poisoned: the protected data may be in an inconsistent partial state. Subsequent `lock()` calls return `Err(PoisonError)` whose `into_inner()` recovers the guard (and `get_mut`). You can recover deliberately or propagate the poison; in `std` there is no automatic rollback.
</details>

<details><summary>What is a deadlock, and what are the standard ways to prevent it?</summary>
A deadlock is a cycle of threads each waiting for a lock/resource held by another. Prevent by: establishing a global lock ordering; avoiding holding one lock while acquiring another; using `try_lock` with timeouts/backoff; minimizing critical sections; and never holding locks across `.await` or blocking I/O. `RwLock` has the same risks plus writer starvation.
</details>

<details><summary>Why is holding a `std::sync::MutexGuard` across an `.await` point a bug?</summary>
Future executors may move and resume the future on another worker thread. `MutexGuard` is `!Send` (on most platforms), so holding it across `.await` makes the future `!Send` and `tokio::spawn` rejects it; even if it were allowed, blocking threads while waiting for async work can deadlock the runtime. Use `tokio::sync::Mutex` when a lock must span `.await`, or scope the std guard before awaiting.
</details>

<details><summary>What is the difference between `std::sync::mpsc` and crossbeam channels?</summary>
`std::sync::mpsc` is single-consumer multi-producer (`Sender`/`Receiver`), with `sync_channel` for bounded buffers and rendezvous(0) semantics. It supports only one consumer (unless you wrap the receiver in a mutex). `crossbeam-channel` (and `flume`) provide MPMC channels, `select!`, non-blocking `try_send`/`try_recv`, and generally higher performance; `tokio::sync::mpsc` is the async MPMC variant.
</details>

<details><summary>What is the difference between `Sender::send` on an unbounded vs bounded channel?</summary>
On an unbounded channel, `send` never blocks (grows memory without limit); on a bounded channel, `send` blocks the current thread until space is available (or fails if the receiver dropped). Bounded channels provide backpressure and bounded memory; use unbounded only when producers cannot outpace consumers or data volume is naturally bounded.
</details>

<details><summary>What does `Condvar::wait` do, and why must it be called in a loop around a predicate?</summary>
`Condvar::wait(guard)` atomically releases the mutex and blocks until notified, then re-acquires the mutex before returning. Spurious wakeups and lost races are possible, so you loop `while !predicate { guard = condvar.wait(guard).unwrap(); }` to recheck the condition under the lock before proceeding.
</details>

<details><summary>What is a `Future`, and what does `poll` return?</summary>
A `Future` is a value representing an asynchronous computation that may not be ready yet. `Future::poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>` either returns `Poll::Ready(value)` or `Poll::Pending`, in which case it arranged for `cx.waker()` to be woken when progress is possible. Futures are lazy: nothing runs until polled.
</details>

<details><summary>Why must an executor poll a future again after it returns `Pending`, and what role does `Waker` play?</summary>
`Pending` means the future cannot make progress with currently available resources; it must have registered the waker with the I/O source/timer/channel. When the event becomes ready, the waker notifies the executor, which schedules a poll. Forgetting to arrange a wakeup leads to a hung future; spurious wakeups must be tolerated.
</details>

<details><summary>What is the state-machine transformation the compiler applies to `async fn`/`async {}`?</summary>
An `async` block becomes a state machine with one variant per `.await` suspension point; local variables that live across an `.await` are stored in that future struct. This is why futures can be large (check size with `size_of_val`) and why borrowing locals across `.await` makes the future self-referential and requires `Pin`.
</details>

<details><summary>What is cancellation safety, and why is it critical for `tokio::select!`?</summary>
When any branch of `select!` completes, the other branch futures are dropped (cancelled). A future is cancellation-safe if dropping it at any `.await` point leaves shared state consistent and loses no progress that matters. E.g., `TcpStream::readable()` is safe; `read_exact` into a caller-owned buffer may have consumed some bytes before being dropped, so use stateful buffered reads or `select!` on a pinned future you continue later.
</details>

<details><summary>What are the rules of `tokio::select!`?</summary>
It polls branches in (randomized unless `biased;`) order; the first to complete wins, and the others are dropped. Branch expressions are evaluated to futures before selection; all branches must be `Unpin` or pinned with `pin!`. Pattern bindings can be used in handlers (`id = async {...} => ...`); a branch with `if` precondition is disabled when false. It is a macro built on `futures::future::poll_fn`-like polling.
</details>

<details><summary>What is the difference between `tokio::spawn` and `std::thread::spawn`?</summary>
`std::thread::spawn` creates an OS thread with its own stack, requires the closure and return type to be `Send + 'static`, and joins explicitly; it costs ~2 MiB stack (virtual) and OS scheduling. `tokio::spawn` spawns a lightweight async task on the runtime, requiring `Future + Send + 'static` (unless using `spawn_local`), runs cooperatively on worker threads, and returns a `JoinHandle` that can be `.await`ed. Blocking work should use `tokio::task::spawn_blocking`.
</details>

<details><summary>What is `thread::scope` useful for compared to `thread::spawn`?</summary>
`thread::scope` creates a scope in which spawned scoped threads are guaranteed to join before `scope` returns, so closures may borrow non-`'static` data from the stack. This is ideal for fork-join parallelism over slices without `Arc` or cloning; panics propagate when joining, and borrowing avoids allocation.
</details>

<details><summary>What is the difference between `AtomicUsize::load(Ordering::Relaxed)` and `Ordering::SeqCst`?</summary>
`Relaxed` guarantees atomicity and a single modification order per atomic location, but no ordering relative to other memory accesses; it is fine for statistics where only the final value matters. `SeqCst` (sequentially consistent) additionally places all SeqCst operations in a single total order across threads, and together with fences gives the strongest, easiest-to-reason-about ordering at some performance cost.
</details>

<details><summary>What do `Acquire` and `Release` establish?</summary>
A `Release` store publishes all prior writes; an `Acquire` load that reads that store (or a release sequence) makes those writes visible to subsequent operations on the acquiring thread. This happens-before edge is the basis of lock-free publication, reference counting, and mutex unlock/lock. Using `Relaxed` on both sides gives no such guarantee.
</details>

<details><summary>Why does `Arc::clone` need a bias hack or special handling in lock-free code?</summary>
Decrementing the refcount with `Release` and incrementing with `Relaxed` is sufficient for normal clones because the count can only drop to zero after all owners, including the cloner, are done with their references; but in code that resurrects/loads a weak reference or shares without ownership (`Arc::from_raw` patterns), `Acquire`/`SeqCst` fences are needed to avoid use-after-free races. `std` handles this internally with `Relaxed` increments and `Acquire`/`Release` on drop.
</details>

<details><summary>What is a work-stealing thread pool, and why do runtimes like Tokio use one?</summary>
Each worker has a local deque of tasks; it pops from its own end (LIFO for locality) while idle workers steal from other workers' opposite ends. This balances load dynamically, keeps hot tasks cache-local, and avoids a single global queue lock bottleneck. Blocking the worker thread (`std::thread::sleep`, sync I/O, CPU-heavy loops) starves the pool, which is why async code must use non-blocking/`spawn_blocking` operations.
</details>

<details><summary>How do `async` drop and RAII interact when a future is cancelled?</summary>
When a future is dropped mid-flight, all local variables live across the current `.await` are dropped in reverse declaration order, running their `Drop` impls (locks release, buffers flush if coded to). But a partially completed multi-step operation is abandoned at that point, so state must be transactional or resumable if cancellation is expected. Cleanup code placed after an `.await` may never run on cancellation; prefer RAII guards.
</details>

<details><summary>What is `tokio::sync::Notify`, and how does it differ from a `Condvar`?</summary>
`Notify` is an async synchronization primitive that lets tasks await a notification (`notified().await`) and lets another task `notify_one`/`notify_waiters`. Unlike `Condvar`, it does not require a mutex guard and notifies async tasks; `notify_one` stores a permit if no waiter is present so the next `notified()` completes immediately. Notifications are not queued per waiter beyond one permit for `notify_one`.
</details>

<details><summary>What is the difference between `RwLock` read and write guards, and what is writer starvation?</summary>
`RwLock` allows many concurrent `read()` guards or one exclusive `write()` guard. Under continuous readers, a waiting writer may be starved if new readers keep acquiring (implementation-dependent fairness). `parking_lot::RwLock` and `tokio::sync::RwLock` have different fairness policies; use `std::sync::RwLock` carefully in hot read-heavy loops and consider `ArcSwap` for read-mostly config.
</details>

<details><summary>How would you implement a minimal single-threaded `block_on` executor?</summary>
Create a `Future` pinned in a `Box` or stack slot, construct a `Waker` backed by a `RawWaker` vtable whose `wake` flags that the future is runnable and unparks/notifies the executor thread, then loop: call `poll`, if `Ready` return it, if `Pending` wait for a wakeup notification and re-poll. Waker must be thread-safe to wake from I/O threads; real executors use thread parking or async I/O reactor events.
</details>

<details><summary>What is the difference between `async` functions and `async` blocks for capturing references?</summary>
`async fn` parameters and locals are captured into the returned future; references borrowed across `.await` become part of the future's lifetime, making it non-`'static` and un-spawnable unless owned or scoped. `async move { ... }` blocks take ownership of used variables, often required to make a `'static` future; mutable references can be moved in if the caller ensures they outlive the task.
</details>

<details><summary>Why are async runtimes "cooperative", and what happens if a task never yields?</summary>
Tasks run until they return `Pending` at an `.await`; a task that performs a long CPU loop or blocking call without yielding monopolizes the worker thread, delaying all other tasks and timers. Tokio has cooperative budgeting for some operations (each `tokio` resource op decrements budget and forces a yield when exhausted); CPU-heavy loops should call `tokio::task::yield_now().await` periodically or move to `spawn_blocking`.
</details>

<details><summary>What is the difference between `tokio::join!`, `try_join!`, and `select!`?</summary>
`join!` polls multiple futures concurrently on one task and waits for all to finish, returning a tuple of outputs. `try_join!` short-circuits on the first `Result::Err`. `select!` returns when the first branch completes and cancels/drops the rest (unless otherwise handled). None of these spawn tasks; they are combinator macros on the current task.
</details>

<details><summary>What does `Send + 'static` on `tokio::spawn` prevent?</summary>
It prevents spawned tasks from holding references to stack data that may be dropped before the task finishes, and prevents moving non-thread-safe values (`Rc`, `RefCell`, `MutexGuard`) between worker threads. Use `Arc` for shared data, `spawn_local` on a `LocalSet` for `!Send` futures (single-threaded), or `tokio::task::scope`-like patterns/structured concurrency for borrowing.
</details>

<details><summary>What is a data race, and how does Rust's type system eliminate it in safe code?</summary>
A data race is two threads accessing the same memory concurrently with at least one write and without synchronization. Rust prevents safe code from causing data races because shared mutation requires `&mut` (exclusive) or interior mutability checked by synchronization types (`Mutex`, atomics), and sending/sharing requires `Send`/`Sync`. UB via `unsafe` or unsound `Send` impls can still create races.
</details>

<details><summary>What is the purpose of `tokio::runtime::Builder` and `Runtime::block_on` versus the `#[tokio::main]` macro?</summary>
`#[tokio::main]` is sugar that creates a runtime (multi-threaded by default, or current-thread with `flavor = "current_thread"`) and calls `block_on(async main)`. `Builder` gives control over worker threads, thread names, blocking pool size, and IO/timer drivers. A runtime must be used from the correct context; calling `block_on` inside an async context panics in Tokio ("Cannot start a runtime from within a runtime").
</details>

<details><summary>What are common sources of false sharing in concurrent Rust code, and how do you fix them?</summary>
Two atomic counters/fields used by different threads placed in the same 64-byte cache line cause cache-line ping-pong (false sharing) and dramatic slowdown. Fix by padding/aligning per-thread data to cache lines (`#[repr(align(64))]`, `crossbeam_utils::CachePadded`) or by sharding counters across threads and aggregating later.
</details>

<details><summary>What is `tokio::time::timeout` and what error does it return?</summary>
It wraps a future and completes with `Err(Elapsed)` if it does not finish within the given duration, dropping the inner future (cancelling it). Returns `Ok(future_output)` on time. `tokio::time::sleep` is a future; timers require Tokio's timer driver enabled (default in `#[tokio::main]`).
</details>

<details><summary>How do `poll_fn` and `futures::future::poll_fn` help write custom futures?</summary>
`poll_fn` creates a future from a closure `FnMut(&mut Context) -> Poll<T>`, removing the need to hand-write a struct and `Future` impl for simple cases (e.g., awaiting readiness of a shared flag). For anything with state across multiple polls, a struct implementing `Future` with explicit fields is clearer, or use `async move {}` blocks.
</details>

<details><summary>If a computation is CPU-bound, should it go inside `tokio::spawn`, `spawn_blocking`, or a separate thread pool?</summary>
Not on Tokio async workers (it starves them). `spawn_blocking` uses a dedicated blocking pool (good for occasional blocking/synchronous calls and coarse CPU work, but the pool is bounded and may queue). For sustained CPU-bound workloads, use a fixed `std::thread` pool (e.g., `rayon`) and `tokio::sync::oneshot`/`mpsc` to return results, or a dedicated runtime/process.
</details>
