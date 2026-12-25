//! Project 93: Distributed Stream Processing Engine (Mini-Flink)
//!
//! Pure-`std` event-time watermark tracker and tumbling window aggregator
//! handling out-of-order events and dropping events behind the watermark.

use std::collections::BTreeMap;

/// Finalized tumbling window aggregate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowResult {
    pub window_start: u64,
    pub window_end: u64,
    pub sum: i64,
    pub count: u64,
}

/// Aggregates streaming `(event_time, value)` events into fixed-size tumbling windows.
#[derive(Debug)]
pub struct TumblingWindowAgg {
    window_size: u64,
    allowed_lateness: u64,
    max_event_time: u64,
    watermark: u64,
    dropped_late: u64,
    windows: BTreeMap<u64, (i64, u64)>,
}

impl TumblingWindowAgg {
    /// Creates an aggregator with fixed `window_size` (> 0) and `allowed_lateness`.
    pub fn new(window_size: u64, allowed_lateness: u64) -> Self {
        assert!(window_size > 0, "window_size must be > 0");
        Self {
            window_size,
            allowed_lateness,
            max_event_time: 0,
            watermark: 0,
            dropped_late: 0,
            windows: BTreeMap::new(),
        }
    }

    /// Current monotonic event-time watermark.
    pub fn watermark(&self) -> u64 {
        self.watermark
    }

    /// Number of late events dropped because `event_time < watermark`.
    pub fn dropped_late(&self) -> u64 {
        self.dropped_late
    }

    /// Ingests an event, updates the watermark, and returns any windows whose
    /// `window_end <= watermark` in ascending `window_start` order.
    pub fn ingest(&mut self, event_time: u64, value: i64) -> Vec<WindowResult> {
        if event_time < self.watermark {
            self.dropped_late += 1;
            return Vec::new();
        }

        let start = (event_time / self.window_size) * self.window_size;
        let entry = self.windows.entry(start).or_insert((0, 0));
        entry.0 += value;
        entry.1 += 1;

        if event_time > self.max_event_time {
            self.max_event_time = event_time;
            let candidate = self.max_event_time.saturating_sub(self.allowed_lateness);
            if candidate > self.watermark {
                self.watermark = candidate;
            }
        }

        let closed_keys: Vec<u64> = self
            .windows
            .keys()
            .copied()
            .take_while(|&ws| ws + self.window_size <= self.watermark)
            .collect();

        let mut emitted = Vec::with_capacity(closed_keys.len());
        for ws in closed_keys {
            if let Some((sum, count)) = self.windows.remove(&ws) {
                emitted.push(WindowResult {
                    window_start: ws,
                    window_end: ws + self.window_size,
                    sum,
                    count,
                });
            }
        }
        emitted
    }

    /// Flushes and emits all remaining open windows in ascending `window_start` order.
    pub fn flush(&mut self) -> Vec<WindowResult> {
        let windows = std::mem::take(&mut self.windows);
        windows
            .into_iter()
            .map(|(ws, (sum, count))| WindowResult {
                window_start: ws,
                window_end: ws + self.window_size,
                sum,
                count,
            })
            .collect()
    }
}
