//! Project 62: Lock-Free Ring Buffer & Custom Allocator
//!
//! Safe public API over a bounded SPSC lock-free ring buffer (`MaybeUninit`,
//! `UnsafeCell`, Acquire/Release atomics, cache-line padding) and a safe bump allocator.

/// Producer endpoint of a bounded lock-free SPSC ring buffer.
pub struct Producer<T> {
    _marker: std::marker::PhantomData<T>,
}

/// Consumer endpoint of a bounded lock-free SPSC ring buffer.
pub struct Consumer<T> {
    _marker: std::marker::PhantomData<T>,
}

/// Creates a bounded SPSC ring buffer with usable capacity `capacity` (must be >= 1).
pub fn spsc_channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    let _ = capacity;
    todo!("allocate power-of-two ring buffer and split into Producer/Consumer")
}

impl<T> Producer<T> {
    /// Attempts to push `value` without blocking. Returns `Err(value)` if full.
    pub fn try_push(&self, value: T) -> Result<(), T> {
        let _ = value;
        todo!("push value using Acquire/Release atomics")
    }

    /// Usable capacity of the ring buffer.
    pub fn capacity(&self) -> usize {
        todo!("return capacity")
    }

    /// Approximate number of elements currently in the queue.
    pub fn len(&self) -> usize {
        todo!("compute tail - head")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Consumer<T> {
    /// Attempts to pop the oldest element without blocking.
    pub fn try_pop(&self) -> Option<T> {
        todo!("pop value using Acquire/Release atomics")
    }

    /// Approximate number of elements currently in the queue.
    pub fn len(&self) -> usize {
        todo!("compute tail - head")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Fixed-size linear bump allocator returning aligned offsets into an owned byte arena.
pub struct BumpAllocator {
    buf: Vec<u8>,
    offset: usize,
}

impl BumpAllocator {
    pub fn new(capacity: usize) -> Self {
        Self {
            buf: vec![0; capacity],
            offset: 0,
        }
    }

    /// Reserves `size` bytes aligned to `align` (must be a power of two).
    /// Returns the starting byte offset, or `None` if out of space.
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
        let _ = (size, align);
        todo!("align offset up and bump cursor if it fits")
    }

    /// Returns a mutable slice over a previously allocated range.
    pub fn slice_mut(&mut self, offset: usize, size: usize) -> Option<&mut [u8]> {
        self.buf.get_mut(offset..offset.checked_add(size)?)
    }

    /// Resets the allocator cursor to zero in O(1).
    pub fn reset(&mut self) {
        todo!("reset offset to 0")
    }

    pub fn used(&self) -> usize {
        self.offset
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.offset)
    }
}
