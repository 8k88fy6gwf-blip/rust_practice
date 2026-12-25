//! Project 0.11: Pomodoro Timer & Stopwatch CLI.
//!
//! Pure-`std` Pomodoro phase state machine, `Duration` formatter, and
//! deterministic stopwatch built around `std::time::Duration` (plus `Instant`
//! helper methods).

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone)]
pub struct Pomodoro {
    work_duration: Duration,
    short_break: Duration,
    long_break: Duration,
    cycles_before_long: usize,
    phase: Phase,
    remaining: Duration,
    completed_work_sessions: usize,
}

/// Format a `Duration` as `MM:SS` (or `HH:MM:SS` when >= 1 hour).
pub fn format_duration(d: Duration) -> String {
    let _ = d;
    todo!()
}

impl Pomodoro {
    pub fn new(
        work_duration: Duration,
        short_break: Duration,
        long_break: Duration,
        cycles_before_long: usize,
    ) -> Self {
        let _ = (work_duration, short_break, long_break, cycles_before_long);
        todo!()
    }

    pub fn phase(&self) -> Phase {
        todo!()
    }

    pub fn remaining(&self) -> Duration {
        todo!()
    }

    pub fn completed_work_sessions(&self) -> usize {
        todo!()
    }

    /// Advance the timer by `elapsed`, transitioning across one or more phases
    /// as needed. Returns the number of work sessions completed during this tick.
    pub fn tick(&mut self, elapsed: Duration) -> usize {
        let _ = elapsed;
        todo!()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stopwatch {
    elapsed: Duration,
    laps: Vec<Duration>,
}

impl Stopwatch {
    pub fn new() -> Self {
        todo!()
    }

    pub fn advance(&mut self, delta: Duration) {
        let _ = delta;
        todo!()
    }

    pub fn record_lap(&mut self) -> Duration {
        todo!()
    }

    pub fn elapsed(&self) -> Duration {
        todo!()
    }

    pub fn laps(&self) -> &[Duration] {
        todo!()
    }

    pub fn reset(&mut self) {
        todo!()
    }
}
