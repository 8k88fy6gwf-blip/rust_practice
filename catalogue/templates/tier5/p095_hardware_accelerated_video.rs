//! Project 95: Hardware-Accelerated Video Transcoder & Compositor
//!
//! Pure-`std` presentation-timestamp (PTS) frame reorder buffer for handling
//! out-of-order decoded frames (e.g., B-frames) and dropping stale/duplicate frames.

/// Buffers decoded frames and emits them strictly in ascending PTS order.
#[derive(Debug)]
pub struct PtsReorderBuffer<T> {
    // max_depth, last_emitted PTS, and BTreeMap<u64, T>.
    _marker: std::marker::PhantomData<T>,
}

impl<T> PtsReorderBuffer<T> {
    /// Creates a reorder buffer that begins emitting once more than `max_depth` frames are buffered.
    pub fn new(max_depth: usize) -> Self {
        let _ = max_depth;
        todo!("initialize empty reorder buffer")
    }

    /// Pushes a decoded frame with presentation timestamp `pts`.
    /// Returns `false` if the frame is stale (`pts <= last_emitted`) or a duplicate.
    /// Otherwise inserts it and returns `true`.
    pub fn push(&mut self, pts: u64, frame: T) -> bool {
        let _ = (pts, frame);
        todo!("reject stale/duplicate PTS and store frame")
    }

    /// Pops the lowest-PTS frame if the buffer holds more than `max_depth` frames.
    pub fn pop_ready(&mut self) -> Option<(u64, T)> {
        todo!("emit earliest frame when buffer exceeds max_depth")
    }

    /// Drains all remaining buffered frames in strictly ascending PTS order.
    pub fn flush(&mut self) -> Vec<(u64, T)> {
        todo!("drain remaining frames in PTS order and update last_emitted")
    }

    /// Number of frames currently buffered.
    pub fn len(&self) -> usize {
        todo!("return buffered frame count")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
