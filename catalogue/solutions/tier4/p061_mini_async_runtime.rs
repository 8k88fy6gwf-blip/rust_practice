//! Project 61: Mini Async Runtime
//!
//! Pure-`std` cooperative async executor, `RawWakerVTable` waker plumbing,
//! and tick-based timer queue for polling `Future` state machines.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

/// Unique identifier assigned to a spawned task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub u64);

struct FlagWaker {
    notified: AtomicBool,
}

fn flag_raw_waker(arc: Arc<FlagWaker>) -> RawWaker {
    RawWaker::new(Arc::into_raw(arc) as *const (), &FLAG_VTABLE)
}

unsafe fn flag_clone(ptr: *const ()) -> RawWaker {
    // SAFETY: `ptr` was created by `Arc::into_raw` in `flag_raw_waker` and stays alive
    // until `flag_drop` decrements its strong count.
    unsafe {
        Arc::increment_strong_count(ptr as *const FlagWaker);
    }
    RawWaker::new(ptr, &FLAG_VTABLE)
}

unsafe fn flag_wake(ptr: *const ()) {
    // SAFETY: Ownership of one `Arc` strong reference is transferred by `wake`.
    let arc = unsafe { Arc::from_raw(ptr as *const FlagWaker) };
    arc.notified.store(true, Ordering::Release);
}

unsafe fn flag_wake_by_ref(ptr: *const ()) {
    // SAFETY: `ptr` points to a live `FlagWaker` for the duration of this call.
    let waker = unsafe { &*(ptr as *const FlagWaker) };
    waker.notified.store(true, Ordering::Release);
}

unsafe fn flag_drop(ptr: *const ()) {
    // SAFETY: Matches the strong count owned by this `RawWaker`.
    unsafe {
        drop(Arc::from_raw(ptr as *const FlagWaker));
    }
}

static FLAG_VTABLE: RawWakerVTable =
    RawWakerVTable::new(flag_clone, flag_wake, flag_wake_by_ref, flag_drop);

/// Drives a single future to completion on the current thread using a `RawWakerVTable`.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let flag = Arc::new(FlagWaker {
        notified: AtomicBool::new(true),
    });
    // SAFETY: `FLAG_VTABLE` upholds all `RawWaker` ownership and refcount invariants.
    let waker = unsafe { Waker::from_raw(flag_raw_waker(Arc::clone(&flag))) };
    let mut cx = Context::from_waker(&waker);

    loop {
        flag.notified.store(false, Ordering::Release);
        if let Poll::Ready(val) = future.as_mut().poll(&mut cx) {
            return val;
        }
        if !flag.notified.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
    }
}

/// Future that yields `Poll::Pending` exactly `yields` times before completing.
pub struct YieldCountdown {
    total: usize,
    remaining: usize,
}

impl YieldCountdown {
    pub fn new(yields: usize) -> Self {
        Self {
            total: yields,
            remaining: yields,
        }
    }
}

impl Future for YieldCountdown {
    type Output = usize;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            Poll::Ready(self.total + 1)
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct TimerState {
    now: u64,
    waiters: BTreeMap<u64, Vec<Waker>>,
}

/// A handle used by futures to schedule tick-based wakeups.
#[derive(Clone)]
pub struct TimerHandle {
    state: Rc<RefCell<TimerState>>,
}

impl TimerHandle {
    /// Returns the executor's current logical tick.
    pub fn now(&self) -> u64 {
        self.state.borrow().now
    }

    /// Creates a future that resolves once the logical clock reaches `now() + ticks`.
    pub fn sleep_ticks(&self, ticks: u64) -> Sleep {
        let deadline = self.now().saturating_add(ticks);
        Sleep {
            deadline,
            registered: false,
            state: Rc::clone(&self.state),
        }
    }
}

/// Future that completes when the executor clock reaches `deadline`.
pub struct Sleep {
    deadline: u64,
    registered: bool,
    state: Rc<RefCell<TimerState>>,
}

impl Future for Sleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.state.borrow_mut();
        if state.now >= self.deadline {
            return Poll::Ready(());
        }
        if !self.registered {
            let deadline = self.deadline;
            state.waiters.entry(deadline).or_default().push(cx.waker().clone());
            drop(state);
            self.registered = true;
        }
        Poll::Pending
    }
}

struct TaskWakerData {
    id: TaskId,
    ready: Rc<RefCell<VecDeque<TaskId>>>,
}

fn task_raw_waker(data: Rc<TaskWakerData>) -> RawWaker {
    RawWaker::new(Rc::into_raw(data) as *const (), &TASK_VTABLE)
}

unsafe fn task_clone(ptr: *const ()) -> RawWaker {
    // SAFETY: `ptr` comes from `Rc::into_raw`; single-threaded executor keeps it on one thread.
    unsafe {
        Rc::increment_strong_count(ptr as *const TaskWakerData);
    }
    RawWaker::new(ptr, &TASK_VTABLE)
}

unsafe fn task_wake(ptr: *const ()) {
    // SAFETY: Ownership of one `Rc` strong reference is transferred by `wake`.
    let data = unsafe { Rc::from_raw(ptr as *const TaskWakerData) };
    data.ready.borrow_mut().push_back(data.id);
}

unsafe fn task_wake_by_ref(ptr: *const ()) {
    // SAFETY: `ptr` is valid for the duration of `wake_by_ref`.
    let data = unsafe { &*(ptr as *const TaskWakerData) };
    data.ready.borrow_mut().push_back(data.id);
}

unsafe fn task_drop(ptr: *const ()) {
    // SAFETY: Matches the strong count owned by this `RawWaker`.
    unsafe {
        drop(Rc::from_raw(ptr as *const TaskWakerData));
    }
}

static TASK_VTABLE: RawWakerVTable =
    RawWakerVTable::new(task_clone, task_wake, task_wake_by_ref, task_drop);

type BoxFuture = Pin<Box<dyn Future<Output = ()>>>;

/// Single-threaded cooperative task executor with a tick-based timer queue.
pub struct Executor {
    next_id: u64,
    tasks: HashMap<TaskId, BoxFuture>,
    ready: Rc<RefCell<VecDeque<TaskId>>>,
    timer: Rc<RefCell<TimerState>>,
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

impl Executor {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            tasks: HashMap::new(),
            ready: Rc::new(RefCell::new(VecDeque::new())),
            timer: Rc::new(RefCell::new(TimerState {
                now: 0,
                waiters: BTreeMap::new(),
            })),
        }
    }

    /// Returns a cloneable handle to the executor's logical timer.
    pub fn timer(&self) -> TimerHandle {
        TimerHandle {
            state: Rc::clone(&self.timer),
        }
    }

    /// Spawns a future onto the executor and enqueues it as ready.
    pub fn spawn<F>(&mut self, future: F) -> TaskId
    where
        F: Future<Output = ()> + 'static,
    {
        let id = TaskId(self.next_id);
        self.next_id += 1;
        self.tasks.insert(id, Box::pin(future));
        self.ready.borrow_mut().push_back(id);
        id
    }

    /// Number of unfinished tasks still owned by the executor.
    pub fn active_tasks(&self) -> usize {
        self.tasks.len()
    }

    /// Polls all currently ready tasks until the ready queue empties.
    /// Returns the total number of `poll` calls executed.
    pub fn run_until_idle(&mut self) -> usize {
        let mut polls = 0;
        loop {
            let id = match self.ready.borrow_mut().pop_front() {
                Some(id) => id,
                None => break,
            };
            let Some(mut fut) = self.tasks.remove(&id) else {
                continue;
            };
            let waker_data = Rc::new(TaskWakerData {
                id,
                ready: Rc::clone(&self.ready),
            });
            // SAFETY: Single-threaded executor ensures `Rc` wakers never cross threads,
            // and `TASK_VTABLE` preserves exact strong reference counts.
            let waker = unsafe { Waker::from_raw(task_raw_waker(waker_data)) };
            let mut cx = Context::from_waker(&waker);
            polls += 1;
            if let Poll::Pending = fut.as_mut().poll(&mut cx) {
                self.tasks.insert(id, fut);
            }
        }
        polls
    }

    /// Advances the logical clock to `tick`, waking any timers with `deadline <= tick`.
    /// Does nothing if `tick` is behind the current clock.
    pub fn advance_to(&mut self, tick: u64) {
        let mut state = self.timer.borrow_mut();
        if tick <= state.now {
            return;
        }
        state.now = tick;
        let expired_keys: Vec<u64> = state.waiters.range(..=tick).map(|(&k, _)| k).collect();
        let mut to_wake = Vec::new();
        for key in expired_keys {
            if let Some(ws) = state.waiters.remove(&key) {
                to_wake.extend(ws);
            }
        }
        drop(state);
        for w in to_wake {
            w.wake();
        }
    }
}
