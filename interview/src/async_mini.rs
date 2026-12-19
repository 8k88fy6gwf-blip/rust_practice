//! A minimal single-threaded async executor and manually written Future.
//!
//! This shows what `async`/`await` lowers to (a state machine implementing
//! `Future::poll`) and how a Waker reschedules a task. For real async I/O
//! and networking see `projects/tokio-service` (Tokio).

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn raw_waker(flag: Arc<AtomicBool>) -> RawWaker {
    let ptr = Arc::into_raw(flag) as *const ();
    RawWaker::new(ptr, &WAKER_VTABLE)
}

const WAKER_VTABLE: RawWakerVTable = RawWakerVTable::new(
    // clone
    |ptr| {
        let arc = unsafe { Arc::from_raw(ptr as *const AtomicBool) };
        let cloned = Arc::clone(&arc);
        std::mem::forget(arc);
        raw_waker(cloned)
    },
    // wake (consumes the Arc reference)
    |ptr| {
        let arc = unsafe { Arc::from_raw(ptr as *const AtomicBool) };
        arc.store(true, Ordering::Release);
    },
    // wake_by_ref (does not consume)
    |ptr| {
        let arc = unsafe { Arc::from_raw(ptr as *const AtomicBool) };
        let cloned = Arc::clone(&arc);
        std::mem::forget(arc);
        cloned.store(true, Ordering::Release);
    },
    // drop
    |ptr| {
        drop(unsafe { Arc::from_raw(ptr as *const AtomicBool) });
    },
);

/// Drive a future to completion on the current thread. `YieldNow`-style
/// futures set the wake flag; blocking futures would stall (no I/O reactor).
pub fn block_on<F: Future>(future: F) -> F::Output {
    let flag = Arc::new(AtomicBool::new(false));
    let waker = unsafe { Waker::from_raw(raw_waker(Arc::clone(&flag))) };
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => {
                while !flag.swap(false, Ordering::AcqRel) {
                    std::thread::yield_now();
                }
            }
        }
    }
}

/// Future that yields exactly once: returns Pending after waking itself,
/// then Ready on the next poll.
pub struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

pub async fn add_after_yield(a: i32, b: i32) -> i32 {
    YieldNow { yielded: false }.await;
    a + b
}

pub async fn sum_async(values: &[i32]) -> i32 {
    let mut total = 0;
    for &v in values {
        YieldNow { yielded: false }.await;
        total += v;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_on_async_add() {
        assert_eq!(block_on(add_after_yield(2, 3)), 5);
    }

    #[test]
    fn futures_yield_multiple_times() {
        let nums = [1, 2, 3, 4];
        assert_eq!(block_on(sum_async(&nums)), 10);
    }

    #[test]
    fn manual_future_can_complete_immediately() {
        struct Ready(i32);
        impl Future for Ready {
            type Output = i32;
            fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
                Poll::Ready(self.0)
            }
        }
        assert_eq!(block_on(Ready(42)), 42);
    }
}
