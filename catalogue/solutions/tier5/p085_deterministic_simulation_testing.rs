//! Project 85: Deterministic Simulation Testing Engine
//!
//! Pure-`std` deterministic `XorShift64` PRNG, virtual clock, and discrete-event
//! scheduler driven solely by a `u64` seed.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Fast, deterministic XorShift64 pseudo-random number generator.
#[derive(Debug, Clone)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Seeds the generator (replaces `0` with a fixed non-zero constant).
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed };
        Self { state }
    }

    /// Generates the next deterministic `u64`.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Returns a deterministic integer in `0..bound`.
    pub fn next_range(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "bound must be > 0");
        self.next_u64() % bound
    }
}

/// Deterministic event popped from the simulator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimEvent {
    pub at: u64,
    pub seq: u64,
    pub label: String,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct QueuedEvent {
    at: u64,
    seq: u64,
    label: String,
}

impl Ord for QueuedEvent {
    fn cmp(&self, other: &Self) -> Ordering {
        other.at.cmp(&self.at).then_with(|| other.seq.cmp(&self.seq))
    }
}

impl PartialOrd for QueuedEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Single-threaded deterministic simulator with virtual clock and seeded jitter.
pub struct Simulator {
    now: u64,
    next_seq: u64,
    rng: XorShift64,
    queue: BinaryHeap<QueuedEvent>,
}

impl Simulator {
    pub fn new(seed: u64) -> Self {
        Self {
            now: 0,
            next_seq: 0,
            rng: XorShift64::new(seed),
            queue: BinaryHeap::new(),
        }
    }

    /// Current virtual timestamp.
    pub fn now(&self) -> u64 {
        self.now
    }

    /// Schedules an event after `delay` virtual ticks.
    pub fn schedule_after(&mut self, delay: u64, label: impl Into<String>) -> u64 {
        let at = self.now.saturating_add(delay);
        let seq = self.next_seq;
        self.next_seq += 1;
        self.queue.push(QueuedEvent {
            at,
            seq,
            label: label.into(),
        });
        at
    }

    /// Schedules an event with deterministic jitter in `0..=max_jitter` added to `base_delay`.
    pub fn schedule_jittered(
        &mut self,
        base_delay: u64,
        max_jitter: u64,
        label: impl Into<String>,
    ) -> u64 {
        let jitter = self.rng.next_range(max_jitter.saturating_add(1));
        self.schedule_after(base_delay.saturating_add(jitter), label)
    }

    /// Pops and returns the earliest event (breaking ties by insertion `seq`), advancing `now`.
    pub fn step(&mut self) -> Option<SimEvent> {
        let ev = self.queue.pop()?;
        self.now = ev.at;
        Some(SimEvent {
            at: ev.at,
            seq: ev.seq,
            label: ev.label,
        })
    }

    /// Drains all scheduled events in deterministic order.
    pub fn run_all(&mut self) -> Vec<SimEvent> {
        let mut out = Vec::new();
        while let Some(ev) = self.step() {
            out.push(ev);
        }
        out
    }
}
