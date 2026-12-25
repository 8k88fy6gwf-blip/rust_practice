//! Project 0.11: Pomodoro Timer & Stopwatch CLI — Reference Solution.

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

pub fn format_duration(d: Duration) -> String {
    let total_secs = d.as_secs();
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

impl Pomodoro {
    pub fn new(
        work_duration: Duration,
        short_break: Duration,
        long_break: Duration,
        cycles_before_long: usize,
    ) -> Self {
        Self {
            work_duration,
            short_break,
            long_break,
            cycles_before_long: cycles_before_long.max(1),
            phase: Phase::Work,
            remaining: work_duration,
            completed_work_sessions: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn remaining(&self) -> Duration {
        self.remaining
    }

    pub fn completed_work_sessions(&self) -> usize {
        self.completed_work_sessions
    }

    pub fn tick(&mut self, mut elapsed: Duration) -> usize {
        let mut finished = 0usize;
        while elapsed >= self.remaining && !self.remaining.is_zero() {
            elapsed -= self.remaining;
            match self.phase {
                Phase::Work => {
                    self.completed_work_sessions += 1;
                    finished += 1;
                    if self.completed_work_sessions % self.cycles_before_long == 0 {
                        self.phase = Phase::LongBreak;
                        self.remaining = self.long_break;
                    } else {
                        self.phase = Phase::ShortBreak;
                        self.remaining = self.short_break;
                    }
                }
                Phase::ShortBreak | Phase::LongBreak => {
                    self.phase = Phase::Work;
                    self.remaining = self.work_duration;
                }
            }
        }
        self.remaining = self.remaining.saturating_sub(elapsed);
        finished
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stopwatch {
    elapsed: Duration,
    laps: Vec<Duration>,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&mut self, delta: Duration) {
        self.elapsed += delta;
    }

    pub fn record_lap(&mut self) -> Duration {
        self.laps.push(self.elapsed);
        self.elapsed
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn laps(&self) -> &[Duration] {
        &self.laps
    }

    pub fn reset(&mut self) {
        self.elapsed = Duration::ZERO;
        self.laps.clear();
    }
}
