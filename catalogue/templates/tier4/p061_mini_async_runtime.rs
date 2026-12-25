//! Project 61: Mini Async Runtime
//!
//! Pure-`std` cooperative async executor, `RawWakerVTable` waker plumbing,
//! and tick-based timer queue for polling `Future` state machines.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Unique identifier assigned to a spawned task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub u64);

/// A handle used by futures to schedule tick-based wakeups.
#[derive(Clone)]
pub struct TimerHandle {
    // Internal state goes here.
}

impl TimerHandle {
    /// Returns the executor's current logical tick.
    pub fn now(&self) -> u64 {
        todo!("return current logical tick")
    }

    /// Creates a future that resolves once the logical clock reaches `now() + ticks`.
    pub fn sleep_ticks(&self, ticks: u64) -> Sleep {
        let _ = ticks;
        todo!("create a Sleep future for the target tick")
    }
}

/// Future that completes when the executor clock reaches `deadline`.
pub struct Sleep {
    deadline: u64,
    registered: bool,
    // Internal handle to timer wheel.
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = cx;
        todo!("check deadline and register waker if pending")
    }
}

/// Future that yields `Poll::Pending` exactly `remaining` times before completing.
pub struct YieldCountdown {
    remaining: usize,
}

impl YieldCountdown {
    pub fn new(yields: usize) -> Self {
        Self { remaining: yields }
    }
}

impl Future for YieldCountdown {
    type Output = usize;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = cx;
        todo!("decrement remaining, wake self if pending, else return Ready")
    }
}

/// Drives a single future to completion on the current thread using a `RawWakerVTable`.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let _ = future;
    todo!("poll future with a real Waker until Poll::Ready")
}

/// Single-threaded cooperative task executor with a tick-based timer queue.
pub struct Executor {
    // Internal task table, ready queue, and timer queue.
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

impl Executor {
    pub fn new() -> Self {
        todo!("initialize empty executor")
    }

    /// Returns a cloneable handle to the executor's logical timer.
    pub fn timer(&self) -> TimerHandle {
        todo!("return timer handle")
    }

    /// Spawns a future onto the executor and enqueues it as ready.
    pub fn spawn<F>(&mut self, future: F) -> TaskId
    where
        F: Future<Output = ()> + 'static,
    {
        let _ = future;
        todo!("store boxed pinned future and enqueue TaskId")
    }

    /// Number of unfinished tasks still owned by the executor.
    pub fn active_tasks(&self) -> usize {
        todo!("return count of unfinished tasks")
    }

    /// Polls all currently ready tasks until the ready queue empties.
    /// Returns the total number of `poll` calls executed.
    pub fn run_until_idle(&mut self) -> usize {
        todo!("drain ready queue and poll tasks")
    }

    /// Advances the logical clock to `tick`, waking any timers with `deadline <= tick`.
    /// Does nothing if `tick` is behind the current clock.
    pub fn advance_to(&mut self, tick: u64) {
        let _ = tick;
        todo!("advance clock and wake expired timers")
    }
}
