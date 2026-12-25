//! Project 95: Hardware-Accelerated Video Transcoder & Compositor
//!
//! Pure-`std` presentation-timestamp (PTS) frame reorder buffer for handling
//! out-of-order decoded frames (e.g., B-frames) and dropping stale/duplicate frames.

use std::collections::BTreeMap;

/// Buffers decoded frames and emits them strictly in ascending PTS order.
#[derive(Debug)]
pub struct PtsReorderBuffer<T> {
    max_depth: usize,
    last_emitted: Option<u64>,
    frames: BTreeMap<u64, T>,
}

impl<T> PtsReorderBuffer<T> {
    /// Creates a reorder buffer that begins emitting once more than `max_depth` frames are buffered.
    pub fn new(max_depth: usize) -> Self {
        Self {
            max_depth,
            last_emitted: None,
            frames: BTreeMap::new(),
        }
    }

    /// Pushes a decoded frame with presentation timestamp `pts`.
    /// Returns `false` if the frame is stale (`pts <= last_emitted`) or a duplicate.
    /// Otherwise inserts it and returns `true`.
    pub fn push(&mut self, pts: u64, frame: T) -> bool {
        if let Some(last) = self.last_emitted {
            if pts <= last {
                return false;
            }
        }
        if self.frames.contains_key(&pts) {
            return false;
        }
        self.frames.insert(pts, frame);
        true
    }

    /// Pops the lowest-PTS frame if the buffer holds more than `max_depth` frames.
    pub fn pop_ready(&mut self) -> Option<(u64, T)> {
        if self.frames.len() <= self.max_depth {
            return None;
        }
        let (pts, frame) = self.frames.pop_first()?;
        self.last_emitted = Some(pts);
        Some((pts, frame))
    }

    /// Drains all remaining buffered frames in strictly ascending PTS order.
    pub fn flush(&mut self) -> Vec<(u64, T)> {
        let mut out = Vec::with_capacity(self.frames.len());
        while let Some((pts, frame)) = self.frames.pop_first() {
            self.last_emitted = Some(pts);
            out.push((pts, frame));
        }
        out
    }

    /// Number of frames currently buffered.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}
