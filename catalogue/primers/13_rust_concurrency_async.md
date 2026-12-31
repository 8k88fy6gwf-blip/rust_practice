# Concurrency & Async from First Principles

Two threads that never communicate are just two programs sharing a clock. The moment they touch the same memory, the program's meaning depends on interleavings, and a bug can hide for a million runs. Rust's answer has two halves: make data races impossible in safe code by encoding ownership across threads in the type system, then expose explicit shared-state and message-passing tools whose contracts are visible in their types.

Async builds on the same foundation from the other direction. Instead of giving every waiting task a thread, it turns each task into a state machine that an executor polls. This primer develops the mental models behind OS threads, `Send` and `Sync`, locks and atomics, channels, the `Future` trait, and Tokio, always asking the same question: what invariant does this abstraction maintain, and what does it cost?

## Threads, Ownership, and Scoped Concurrency

An OS thread is a schedulable execution context with its own stack and registers, but all threads in a process share one address space: the heap, statics, and any references passed between them. `std::thread::spawn` starts a thread and returns a `JoinHandle<T>`. The closure must be `Send + 'static`, because the new thread may outlive the current stack frame, and everything it captures must be safe to move across threads and carry no borrowed non-`'static` data.

```rust
use std::thread;

let handle = thread::spawn(|| {
    let mut sum = 0u64;
    for i in 1..=1_000_000 {
        sum += i;
    }
    sum
});

assert_eq!(handle.join().unwrap(), 500_000_500_000);
```

`join()` blocks until the thread ends and returns `Result<T, Box<dyn Any + Send + 'static>>`: the error is the panic payload if the thread panicked. A panicking thread does not bring down the process, but the panic is delivered to whoever joins it.

The `'static` bound is the first friction point. Scoped threads remove it. `thread::scope` guarantees that every thread spawned inside the scope is joined before `scope` returns, so those threads can borrow from the parent stack:

```rust
use std::thread;

let data = vec![1, 2, 3, 4, 5, 6];
let mut totals = vec![0; 3];

thread::scope(|s| {
    for (chunk, total) in data.chunks(2).zip(totals.iter_mut()) {
        s.spawn(move || *total = chunk.iter().sum::<i32>());
    }
});
assert_eq!(totals, vec![3, 7, 11]);
```

This is structured concurrency in miniature: every child lifetime is contained in the parent scope, so the borrow checker can prove that borrowed data outlives every thread using it. If a scoped thread panics, `scope` propagates the panic after joining the rest. Threads are relatively expensive (a kernel scheduling entity plus a stack mapping, often several hundred kilobytes of virtual memory), so they suit CPU-bound parallelism and modest concurrency, not tens of thousands of waiting sockets.

## Data Races, Race Conditions, Send and Sync

Two definitions must stay separate:

- A **data race** is two threads accessing the same memory location, at least one writing, with no synchronization ordering the accesses. In Rust and C++, a data race is undefined behavior.
- A **race condition** is any timing-dependent correctness bug: a check-then-act, a lost update, a wrong order of externally visible events. A program can be free of data races and still have race conditions.

Safe Rust prevents data races, not race conditions. For example, this compiles but is broken when two threads run it:

```rust
use std::collections::HashMap;
use std::sync::Mutex;

let store = Mutex::new(HashMap::<String, u32>::new());
// SAFE Rust, yet racy: both threads can pass the check before either inserts.
if !store.lock().unwrap().contains_key("k") {
    store.lock().unwrap().insert("k".to_string(), 1);
}
```

The type system tracks cross-thread access with two auto traits:

```text
Send: a value of type T may be moved to another thread.
Sync: a value of type &T may be shared with another thread (T: Sync <=> &T: Send).
```

| Type | `Send` | `Sync` | Reason |
| :--- | :--- | :--- | :--- |
| `Rc<T>` | no | no | non-atomic reference count; clones would race |
| `Arc<T>` | iff `T: Send + Sync` | iff `T: Send + Sync` | atomic count, but a shared `T` must be safe to share and move |
| `Cell<T>`, `RefCell<T>` | iff `T: Send` | no | mutation through `&T` with no synchronization |
| `Mutex<T>` | iff `T: Send` | iff `T: Send` | lock moves exclusive access between threads |
| `RwLock<T>` | iff `T: Send` | iff `T: Send + Sync` | readers hold `&T` concurrently, writers hold `&mut T` |
| `AtomicU64` | yes | yes | atomic operations on shared references |
| `*const T`, `*mut T` | no | no | no validity or aliasing guarantees |

`Send` and `Sync` are auto traits: the compiler derives them structurally for structs and enums. `RefCell<T>` is `Send` because you can move one to another thread, but it is not `Sync`, so two threads cannot share `&RefCell<T>`. This fails to compile:

```rust
use std::cell::RefCell;
use std::thread;

let counter = RefCell::new(0);
thread::scope(|s| {
    s.spawn(|| *counter.borrow_mut() += 1); // error[E0277]:
    s.spawn(|| *counter.borrow_mut() += 1); // `RefCell<i32>` cannot be shared between threads safely
});
```

The compiler is enforcing `&T: Send` only when `T: Sync`. Moving an `Rc` into `thread::spawn` fails for the same structural reason: `Rc` does not implement `Send`. You can opt out of an auto trait with a marker field such as `PhantomData<Rc<()>>`, and you can opt in with `unsafe impl Send`/`unsafe impl Sync` (primer 14); an unsafe impl is a proof obligation that every shared method stays thread-safe.

## Mutual Exclusion, Coordination, and Channels

### Mutex, poisoning, and guards

`Mutex<T>` wraps a value and grants access only to the holder of its guard. `lock()` returns `LockResult<MutexGuard<'_, T>>`; the guard dereferences to `&T` and `&mut T` and releases the lock in `Drop`.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0u64));
let mut handles = Vec::new();
for _ in 0..4 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        for _ in 0..10_000 {
            *counter.lock().unwrap() += 1;
        }
    }));
}
for handle in handles {
    handle.join().unwrap();
}
assert_eq!(*counter.lock().unwrap(), 40_000);
```

`Arc` shares ownership across threads; `Mutex` shares mutation. The temporary guard is dropped at the end of the `+=` statement, so the critical section is exactly one read-modify-write. Split that across two lock acquisitions and updates are lost. `std::sync::Mutex` is not reentrant: locking it again on the same thread while a guard is live deadlocks or panics.

If a thread panics while holding a guard, the mutex becomes **poisoned** because the protected value may violate its invariants. Later `lock()` calls return `Err(PoisonError<MutexGuard>)`. Recovery is explicit:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let shared = Arc::new(Mutex::new(vec![1, 2]));
let writer = {
    let shared = Arc::clone(&shared);
    thread::spawn(move || {
        let mut guard = shared.lock().unwrap();
        guard.push(3);
        panic!("panic while holding the lock poisons it");
    })
};
assert!(writer.join().is_err());
// Choose to trust the state again; `into_inner` returns the guard.
let guard = shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
assert_eq!(guard.as_slice(), &[1, 2, 3]);
```

Poisoning reports that a panic happened, not that the data is corrupt; you decide whether the invariant survived. `RwLock<T>` generalizes this to many readers or one writer (`read()` / `write()`), with the same poisoning rules.

### Condition variables

`Condvar` parks a thread until a predicate changes, without busy-waiting. `wait(guard)` atomically releases the mutex and sleeps, then reacquires the mutex before returning, so a `while` loop must re-check the predicate to handle spurious wakeups and stolen notifications:

```rust
use std::sync::{Arc, Condvar, Mutex};

let pair = Arc::new((Mutex::new(false), Condvar::new()));
let waiter = {
    let pair = Arc::clone(&pair);
    std::thread::spawn(move || {
        let (lock, cv) = &*pair;
        let mut ready = lock.lock().unwrap();
        while !*ready {
            ready = cv.wait(ready).unwrap(); // unlocks while waiting, relocks on wake
        }
    })
};
let (lock, cv) = &*pair;
std::thread::sleep(std::time::Duration::from_millis(10)); // demo timing only
*lock.lock().unwrap() = true;
cv.notify_one();
waiter.join().unwrap();
```

The notifier should change the predicate while holding the lock and then call `notify_one` or `notify_all`. The lock and the predicate are the synchronization; the sleep in this demo only makes the wait observable.

### Channels, oneshot, and deadlocks

Channels transfer ownership of a message from sender to receiver, so no lock is needed to share data. `std::sync::mpsc` is multi-producer, single-consumer; `channel()` is unbounded, `sync_channel(n)` is bounded.

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel::<u64>();
for i in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(i * i).unwrap());
}
drop(tx); // the channel closes once every Sender is dropped
let mut got: Vec<u64> = rx.iter().collect();
got.sort_unstable();
assert_eq!(got, vec![0, 1, 4]);
```

A bounded channel makes `send` block when full, which becomes backpressure. A **oneshot** is a capacity-one channel used to deliver exactly one reply (a request/response handshake): `mpsc::sync_channel(1)` is the std approximation, and Tokio provides `tokio::sync::oneshot`. `Arc<Mutex<T>>` and multiple channels introduce deadlock risk: two threads locking A then B and B then A can wait forever, as can holding a guard while waiting on a channel whose receiver needs that same lock. Fixes are consistent lock ordering, one lock per invariant, short critical sections, and preferring message passing over nested locks. The `parking_lot` crate is an optional faster lock implementation with different poisoning defaults.

## Atomics and Memory Orderings

Atomics provide indivisible read-modify-write operations on shared memory without a lock, plus explicit ordering between threads. They live in `std::sync::atomic` and are `Sync`, so they can be shared by reference. Each atomic operation takes an `Ordering` that answers: which other memory operations may be reordered around it?

```rust
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static READY: AtomicBool = AtomicBool::new(false);
static DATA: AtomicU32 = AtomicU32::new(0);

// Thread A (writer):
DATA.store(42, Ordering::Relaxed);
READY.store(true, Ordering::Release);

// Thread B (reader), running concurrently:
if READY.load(Ordering::Acquire) {
    // Guaranteed: the DATA store happened-before this load, so 42 is visible.
    assert_eq!(DATA.load(Ordering::Relaxed), 42);
}
```

A `Release` store publishes every earlier write in that thread; an `Acquire` load that observes that store synchronizes with it, and everything before the store happens-before everything after the load. `Relaxed` guarantees only atomicity and per-location modification order; it is enough for statistics and unique ID generators (`fetch_add(1, Relaxed)`), not for publishing data. `AcqRel` is used on read-modify-write operations that both observe and publish. `SeqCst` adds a single total order over all sequentially consistent operations, consistent with program order; it is the strongest and simplest choice, used when several atomics must agree on one global order, at some cost on weakly ordered CPUs such as ARM.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

fn saturating_increment(counter: &AtomicUsize) {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        let next = current.saturating_add(1);
        match counter.compare_exchange_weak(
            current, next, Ordering::AcqRel, Ordering::Relaxed,
        ) {
            Ok(_) => return,
            Err(actual) => current = actual, // another thread won; retry
        }
    }
}
```

`compare_exchange_weak` may fail spuriously, so it belongs in a loop; the failure ordering may not be `Release` or `AcqRel`. Atomics are a foundation for locks and lock-free structures, but they are subtle: if a simple `Mutex` expresses the invariant, use it. `fence(Acquire)` and `fence(Release)` provide standalone barriers for specialized patterns.

## Futures and the Poll Contract

A future is a value that represents a computation which may not be finished yet. The entire async mechanism rests on one trait with one method:

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

`poll` returns `Ready(value)` when finished. If it returns `Pending`, the future must have arranged for `cx.waker()` to be woken when progress becomes possible; otherwise the executor may never poll it again. `poll` must not block: it should perform bounded work and return. Calling an `async fn` does not run its body; it builds a state machine value that does nothing until polled.

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct CountTo(u32);

impl Future for CountTo {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.0 += 1; // CountTo is Unpin, so field access through Pin is allowed
        if self.0 >= 3 {
            Poll::Ready(self.0)
        } else {
            cx.waker().wake_by_ref(); // request another poll
            Poll::Pending
        }
    }
}

struct ThreadWaker(std::thread::Thread);
impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}

assert_eq!(block_on(CountTo(0)), 3);
```

This toy executor parks the thread until the waker calls `unpark`. A real executor owns a queue of woken tasks and a reactor that wakes tasks when I/O is ready. The compiler compiles `async fn` into an anonymous type implementing `Future` whose states are the await points:

```text
async fn two_steps() -> u32 {
    let a = step_one().await;    // State0: poll step_one
    let b = step_two(a).await;   // State1 { a }: poll step_two
    a + b                        // State2: Ready(a + b)
}
```

Every local that is still live across an `.await` is stored inside the generated enum. Because the future's fields can point into its own storage, a future must not move once polling has begun. `Pin<&mut Self>` is the guarantee that the value stays at the same address until dropped; `Unpin` marks types that are safe to move regardless. `Box::pin(fut)` and `std::pin::pin!` produce pinned futures for executors; `Pin::new` works only for `Unpin` types, while `Pin::new_unchecked` is unsafe because the caller promises not to move the value.

## Tokio, Executors, and Cancellation

An executor is the loop that polls futures and schedules woken tasks; a runtime pairs an executor with a reactor, timers, and blocking-thread support. Standard Rust includes the `Future` trait and `Waker`, but no runtime. Tokio is the most common async runtime:

```rust
// Tokio API: requires `tokio = { version = "1", features = ["full"] }`.
#[tokio::main]
async fn main() {
    let task = tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        42
    });
    assert_eq!(task.await.expect("task panicked"), 42);
}
```

`#[tokio::main]` builds a multi-threaded runtime and runs the `main` future on it (`#[tokio::main(flavor = "current_thread")]` builds a single-threaded one). `tokio::spawn` starts a detached task and returns a `JoinHandle<T>`; the future must be `Send + 'static` and its output `Send`. Use `tokio::time::sleep` rather than `std::thread::sleep`; the former yields to the executor, the latter blocks a runtime worker thread.

```rust
// Tokio API: bounded mpsc channel plus a oneshot reply channel.
async fn ping_pong() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(16); // 16 buffered items
    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();

    tokio::spawn(async move {
        if let Some(n) = rx.recv().await {
            let _ = reply_tx.send(n * 2);
        }
    });

    tx.send(21).await.expect("receiver dropped");
    assert_eq!(reply_rx.await.expect("sender dropped"), 42);
}
```

`send(21).await` waits when the buffer is full, so the channel applies backpressure. `recv().await` returns `None` once all senders are dropped. Tokio also offers `broadcast` (every receiver sees every message) and `watch` (latest value only). `tokio::select!` races futures and drops the losers; branches are polled in pseudo-random order unless prefixed with `biased;`. `tokio::time::timeout` wraps a future with a deadline:

```rust
// Tokio API (inside an async context)
use std::time::Duration;

let winner = tokio::select! {
    _ = tokio::time::sleep(Duration::from_secs(5)) => 0,
    v = async { 21 * 2 } => v,
};
assert_eq!(winner, 42);

let result = tokio::time::timeout(Duration::from_millis(100), async {
    tokio::time::sleep(Duration::from_millis(10)).await;
    "done"
})
.await;
assert_eq!(result.unwrap(), "done");
```

**Cancellation in Rust is dropping the future.** Dropping a future at an `.await` runs destructors of locals and abandons the operation at that point. A future is *cancellation safe* if dropping it cannot lose data or break a protocol: `tokio::sync::mpsc::Receiver::recv` and `AsyncReadExt::read` are cancel safe, while `read_exact` and `write_all` are not, because partial progress would be lost. `select!` and `timeout` drop losing futures, so only race cancel-safe operations or keep partial state outside the future.

Blocking work must be moved off async workers:

```rust
// Tokio API: offload blocking or CPU-heavy work to Tokio's blocking pool.
let answer = tokio::task::spawn_blocking(|| {
    std::thread::sleep(std::time::Duration::from_millis(50));
    6 * 7
})
.await
.expect("blocking task panicked");
assert_eq!(answer, 42);
```

`spawn_blocking` runs the closure on a dedicated blocking thread and returns a future for its result. `block_in_place` exists for code already running on a multi-threaded runtime, but `spawn_blocking` is the clearer default.

## Structured Concurrency, Backpressure, and Pitfalls

Structured concurrency means a child task's lifetime is confined to a scope, so cancellation and errors cannot leak. `thread::scope` provides it for threads. In Tokio, `tokio::spawn` detaches: dropping its `JoinHandle` neither cancels the task nor reports its panic. A `JoinSet` groups tasks, joins them, and aborts remaining tasks when dropped:

```rust
// Tokio API: a JoinSet owns its tasks and aborts stragglers when dropped.
#[tokio::main]
async fn main() {
    let mut set = tokio::task::JoinSet::new();
    for i in 0..4u32 {
        set.spawn(async move { i * i });
    }
    let mut total = 0;
    while let Some(result) = set.join_next().await {
        total += result.expect("task panicked");
    }
    assert_eq!(total, 14);
}
```

In real services, pair structured scopes with an explicit shutdown signal (a `watch` channel or `tokio_util::sync::CancellationToken`) and await every task. For backpressure, use bounded channels and await `send`; when load must be shed rather than queued, `try_send` returns an error. Unbounded channels convert an overload problem into unbounded memory growth. A `Semaphore` limits how many operations run concurrently.

| Workload | Prefer | Reason |
| :--- | :--- | :--- |
| CPU-bound parallel computation | OS threads (`thread::scope`, optionally `rayon`) | async adds no compute throughput |
| Blocking I/O, modest concurrency | OS threads | simple; kernel parks blocked threads |
| Many concurrent I/O waiters | async runtime such as Tokio | one thread multiplexes thousands of pending futures |
| Blocking call inside async code | `tokio::task::spawn_blocking` | keeps runtime workers free |
| Shared state in async code | short-lived locks in sync blocks, or `tokio::sync::Mutex` only if held across `.await` | matches lock type to await usage |

- **Holding a `std::sync::MutexGuard` across `.await`.** The guard is `!Send`, so `tokio::spawn` rejects the future; on a current-thread runtime it can compile and deadlock other tasks needing the lock. Scope the guard in a block, clone data out, or use `tokio::sync::Mutex` when a lock truly spans an await.
- **Blocking an async worker.** `std::thread::sleep`, synchronous file I/O, or long CPU loops starve every task assigned to that worker. Use async equivalents, `spawn_blocking`, or dedicated threads.
- **Unbounded channels.** They hide overload until memory is exhausted. Bound queues and make producers wait or fail.
- **Forgetting to wake.** A future that returns `Pending` without registering a wakeup may sleep forever; a future that blocks inside `poll` stalls the executor.
- **Cancelling non-cancel-safe code.** `select!` and `timeout` drop futures; partial reads or writes inside a dropped future can vanish.
- **Deadlock by lock ordering.** Never hold two locks unless every path acquires them in the same order; keep critical sections short.
- **Detached tasks.** Dropping a `JoinHandle` does not stop a task or surface its panic. Track task groups and join them.

## Check yourself

1. **Why does `thread::spawn` require `'static` while `thread::scope` does not?** A detached thread may outlive the current stack frame and its borrowed data; scoped threads are guaranteed to be joined before the scope returns, so shorter borrows are sound.
2. **Can safe Rust contain a race condition?** Yes. Data races are prevented by the type system, but check-then-act or multi-lock ordering bugs can still compile and fail depending on timing.
3. **Is `RefCell<T>` `Send` or `Sync`?** It is `Send` when `T: Send`, but never `Sync`, because `&RefCell<T>` allows unsynchronized mutation from multiple threads.
4. **What does mutex poisoning mean and how do you recover from it?** A panic occurred while a thread held the guard, so the data may be inconsistent; `lock()` returns `Err(PoisonError)`, and you recover with `PoisonError::into_inner()` or `clear_poison()` after deciding the invariant is intact.
5. **What does `Release` on a store plus `Acquire` on the load that observes it guarantee?** All writes before the release store happen-before everything after the acquire load, so the payload values are visible.
6. **What must a future do before returning `Poll::Pending`?** Ensure its waker will be notified when it can make progress, so the executor polls it again; it must not block inside `poll`.
7. **Why does `Future::poll` take `Pin<&mut Self>`?** The compiler-generated state machine can hold references to its own fields across await points, so once polled it must not move; `Pin` encodes that address-stability guarantee.
8. **How do bounded channels and `select!` cancellation interact with correctness?** Bounded channels create backpressure by suspending `send`; `select!` drops unfinished futures, so any raced operation must be cancellation safe or preserve its partial state elsewhere.

## Where to practice

The repository catalogue builds these skills in order. Start with **Tier 0 — Multi-Threaded File Line Counter** for basic `thread::scope` and shared results, then **Tier 1 — Multi-Threaded CPU Ray Tracer** and **Tier 1 — Mini-Redis (Blocking TCP Key-Value Store)** for `Send`/`Sync`, `Mutex`/`RwLock`, channels, and thread pools.

Move to **Tier 2 — Async Reverse Proxy or BitTorrent Client** and **Tier 2 — HTTP/2 & WebSocket Server from Scratch** for Tokio tasks, cancellation, and backpressure, followed by **Tier 3 — Distributed Message Broker (Mini-Kafka)** and **Tier 4 — Mini Async Runtime** to build an executor and `Future` implementation yourself. **Tier 4 — Lock-Free Ring Buffer & Custom Allocator**, **Tier 4 — Lock-Free Concurrent Hash Map**, and **Tier 4 — io_uring Asynchronous Storage & Network Server** go deeper into atomics and memory orderings. The repository's `tokio-service` project is a compact end-to-end async service exercise once the basics are comfortable.
