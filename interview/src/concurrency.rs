//! Threads, Mutex/Condvar, scoped threads, channels, atomics.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};

struct QueueState<T> {
    items: VecDeque<T>,
    capacity: usize,
}

struct QueueShared<T> {
    state: Mutex<QueueState<T>>,
    not_empty: Condvar,
    not_full: Condvar,
}

/// Blocking bounded MPMC queue built from Mutex + two Condvars.
pub struct BoundedQueue<T> {
    shared: Arc<QueueShared<T>>,
}

impl<T> Clone for BoundedQueue<T> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<T> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0);
        Self {
            shared: Arc::new(QueueShared {
                state: Mutex::new(QueueState {
                    items: VecDeque::with_capacity(capacity),
                    capacity,
                }),
                not_empty: Condvar::new(),
                not_full: Condvar::new(),
            }),
        }
    }

    pub fn push(&self, item: T) {
        let mut guard = self.shared.state.lock().unwrap();
        while guard.items.len() >= guard.capacity {
            guard = self.shared.not_full.wait(guard).unwrap();
        }
        guard.items.push_back(item);
        self.shared.not_empty.notify_one();
    }

    pub fn pop(&self) -> T {
        let mut guard = self.shared.state.lock().unwrap();
        loop {
            if let Some(item) = guard.items.pop_front() {
                self.shared.not_full.notify_one();
                return item;
            }
            guard = self.shared.not_empty.wait(guard).unwrap();
        }
    }
}

/// Parallel map using scoped threads and disjoint mutable output slices.
pub fn parallel_map<T, R, F>(input: &[T], threads: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let n = input.len();
    if n == 0 {
        return Vec::new();
    }
    let threads = threads.max(1).min(n);
    let chunk = n.div_ceil(threads);
    let mut out: Vec<Option<R>> = (0..n).map(|_| None).collect();

    std::thread::scope(|scope| {
        for (in_chunk, out_chunk) in input.chunks(chunk).zip(out.chunks_mut(chunk)) {
            scope.spawn(|| {
                for (x, slot) in in_chunk.iter().zip(out_chunk.iter_mut()) {
                    *slot = Some(f(x));
                }
            });
        }
    });

    out.into_iter().map(|x| x.unwrap()).collect()
}

/// Channel pipeline: workers push squared values; collector sums them.
pub fn channel_sum_of_squares(values: Vec<i32>, workers: usize) -> i32 {
    let (tx, rx) = mpsc::channel();
    let values = Arc::new(values);
    let workers = workers.max(1).min(values.len().max(1));
    let chunk = values.len().div_ceil(workers).max(1);

    let mut handles = Vec::new();
    for (w, chunk_vals) in values.chunks(chunk).enumerate() {
        let tx = tx.clone();
        let chunk_vals = chunk_vals.to_vec();
        handles.push(std::thread::spawn(move || {
            for v in chunk_vals {
                tx.send(v * v).unwrap();
            }
            w
        }));
    }
    drop(tx); // important: close the channel when all producers finish

    let sum = rx.iter().sum();
    for h in handles {
        let _ = h.join().unwrap();
    }
    sum
}

pub fn count_with_atomics(threads: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            for _ in 0..increments_per_thread {
                c.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_queue_multiple_producers_consumers() {
        let q = BoundedQueue::new(4);
        let total = std::thread::scope(|s| {
            let mut producers = Vec::new();
            for _ in 0..3 {
                let q = q.clone();
                producers.push(s.spawn(move || {
                    for i in 0..50 {
                        q.push(i);
                    }
                }));
            }
            let mut consumers = Vec::new();
            for _ in 0..2 {
                let q = q.clone();
                consumers.push(s.spawn(move || {
                    let mut sum = 0i64;
                    for _ in 0..75 {
                        sum += q.pop() as i64;
                    }
                    sum
                }));
            }
            for p in producers {
                p.join().unwrap();
            }
            consumers
                .into_iter()
                .map(|c| c.join().unwrap())
                .sum::<i64>()
        });
        // Each producer pushed 0..50 sum = 1225; three producers.
        assert_eq!(total, 3 * 1225);
    }

    #[test]
    fn parallel_map_squares() {
        let input: Vec<i32> = (0..1000).collect();
        let out = parallel_map(&input, 4, |x| x * x);
        assert_eq!(out.len(), 1000);
        assert_eq!(out[31], 31 * 31);
        assert_eq!(out[999], 999 * 999);
    }

    #[test]
    fn channels_preserve_all_items() {
        let vals: Vec<i32> = (1..=100).collect();
        let expected: i32 = vals.iter().map(|x| x * x).sum();
        assert_eq!(channel_sum_of_squares(vals, 4), expected);
    }

    #[test]
    fn atomics_count_updates() {
        assert_eq!(count_with_atomics(5, 10_000), 50_000);
    }
}
