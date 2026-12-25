//! Project 93: Distributed Stream Processing Engine (Mini-Flink)
//!
//! Pure-`std` event-time watermark tracker and tumbling window aggregator
//! handling out-of-order events and dropping events behind the watermark.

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
    // window_size, allowed_lateness, watermark, dropped count, open window buckets.
}

impl TumblingWindowAgg {
    /// Creates an aggregator with fixed `window_size` (> 0) and `allowed_lateness`.
    pub fn new(window_size: u64, allowed_lateness: u64) -> Self {
        let _ = (window_size, allowed_lateness);
        todo!("initialize tumbling window aggregator")
    }

    /// Current monotonic event-time watermark.
    pub fn watermark(&self) -> u64 {
        todo!("return current watermark")
    }

    /// Number of late events dropped because `event_time < watermark`.
    pub fn dropped_late(&self) -> u64 {
        todo!("return count of dropped late events")
    }

    /// Ingests an event, updates the watermark, and returns any windows whose
    /// `window_end <= watermark` in ascending `window_start` order.
    pub fn ingest(&mut self, event_time: u64, value: i64) -> Vec<WindowResult> {
        let _ = (event_time, value);
        todo!("drop if late, accumulate bucket, advance watermark, emit closed windows")
    }

    /// Flushes and emits all remaining open windows in ascending `window_start` order.
    pub fn flush(&mut self) -> Vec<WindowResult> {
        todo!("drain all open window buckets")
    }
}
