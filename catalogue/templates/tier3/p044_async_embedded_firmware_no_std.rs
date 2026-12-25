//! Project 44: Async Embedded Firmware (#![no_std] Hardware)
//!
//! Fixed-capacity, zero-heap-allocation ring buffer suitable for interrupt/DMA
//! pipelines, plus a sliding-window moving average helper.

/// Fixed-capacity FIFO ring buffer backed solely by stack/static storage.
#[derive(Debug, Clone)]
pub struct RingBuffer<T: Copy + Default, const N: usize> {
    buf: [T; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> RingBuffer<T, N> {
    pub fn new() -> Self {
        todo!("initialize empty ring buffer")
    }

    pub fn capacity(&self) -> usize {
        N
    }

    pub fn len(&self) -> usize {
        todo!("return item count")
    }

    pub fn is_empty(&self) -> bool {
        todo!("check if empty")
    }

    pub fn is_full(&self) -> bool {
        todo!("check if full")
    }

    pub fn push(&mut self, item: T) -> Result<(), T> {
        let _ = item;
        todo!("enqueue item or return Err(item) if full")
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!("dequeue oldest item")
    }

    pub fn peek(&self) -> Option<&T> {
        todo!("borrow oldest item without removing")
    }

    pub fn clear(&mut self) {
        todo!("reset indices and length")
    }
}

/// Computes the arithmetic mean of samples currently stored in the ring buffer.
pub fn moving_average<const N: usize>(buf: &RingBuffer<f32, N>) -> Option<f32> {
    let _ = buf;
    todo!("average elements in buffer without allocating")
}
