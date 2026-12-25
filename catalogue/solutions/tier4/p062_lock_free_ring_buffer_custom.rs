//! Project 62: Lock-Free Ring Buffer & Custom Allocator
//!
//! Safe public API over a bounded SPSC lock-free ring buffer (`MaybeUninit`,
//! `UnsafeCell`, Acquire/Release atomics, cache-line padding) and a safe bump allocator.

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[repr(align(64))]
struct CachePadded<T>(T);

struct RingInner<T> {
    buf: Box<[UnsafeCell<MaybeUninit<T>>]>,
    mask: usize,
    capacity: usize,
    head: CachePadded<AtomicUsize>,
    tail: CachePadded<AtomicUsize>,
}

// SAFETY: `RingInner` only allows a single `Producer` to write at `tail` and a single
// `Consumer` to read/take at `head`, synchronized by Release/Acquire atomics on `head`/`tail`.
// Ownership of `T` values transfers across threads, so `T: Send` suffices for `Sync`.
unsafe impl<T: Send> Sync for RingInner<T> {}
unsafe impl<T: Send> Send for RingInner<T> {}

impl<T> Drop for RingInner<T> {
    fn drop(&mut self) {
        let mut head = self.head.0.load(Ordering::Relaxed);
        let tail = self.tail.0.load(Ordering::Relaxed);
        while head != tail {
            let slot = head & self.mask;
            // SAFETY: During `Drop` we have exclusive `&mut self` access, and every index
            // in `[head, tail)` holds an initialized `T` that has not yet been read out.
            unsafe {
                (*self.buf[slot].get()).assume_init_drop();
            }
            head = head.wrapping_add(1);
        }
    }
}

/// Producer endpoint of a bounded lock-free SPSC ring buffer.
pub struct Producer<T> {
    inner: Arc<RingInner<T>>,
    _not_sync: PhantomData<*const ()>,
}

// SAFETY: Only one `Producer` exists per ring buffer; moving it to another thread is safe
// when `T: Send`. It intentionally does not implement `Sync`.
unsafe impl<T: Send> Send for Producer<T> {}

/// Consumer endpoint of a bounded lock-free SPSC ring buffer.
pub struct Consumer<T> {
    inner: Arc<RingInner<T>>,
    _not_sync: PhantomData<*const ()>,
}

// SAFETY: Only one `Consumer` exists per ring buffer; moving it to another thread is safe
// when `T: Send`. It intentionally does not implement `Sync`.
unsafe impl<T: Send> Send for Consumer<T> {}

/// Creates a bounded SPSC ring buffer with usable capacity `capacity` (must be >= 1).
pub fn spsc_channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    assert!(capacity >= 1, "capacity must be at least 1");
    let slots = capacity.next_power_of_two();
    let buf: Vec<UnsafeCell<MaybeUninit<T>>> =
        (0..slots).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect();
    let inner = Arc::new(RingInner {
        buf: buf.into_boxed_slice(),
        mask: slots - 1,
        capacity,
        head: CachePadded(AtomicUsize::new(0)),
        tail: CachePadded(AtomicUsize::new(0)),
    });
    (
        Producer {
            inner: Arc::clone(&inner),
            _not_sync: PhantomData,
        },
        Consumer {
            inner,
            _not_sync: PhantomData,
        },
    )
}

impl<T> Producer<T> {
    /// Attempts to push `value` without blocking. Returns `Err(value)` if full.
    pub fn try_push(&self, value: T) -> Result<(), T> {
        let tail = self.inner.tail.0.load(Ordering::Relaxed);
        let head = self.inner.head.0.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.inner.capacity {
            return Err(value);
        }
        let slot = tail & self.inner.mask;
        // SAFETY: Since `tail - head < capacity <= slots`, this slot is not currently
        // visible to the consumer, and this is the sole producer thread.
        unsafe {
            (*self.inner.buf[slot].get()).write(value);
        }
        self.inner.tail.0.store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Usable capacity of the ring buffer.
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }

    /// Approximate number of elements currently in the queue.
    pub fn len(&self) -> usize {
        let tail = self.inner.tail.0.load(Ordering::Relaxed);
        let head = self.inner.head.0.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Consumer<T> {
    /// Attempts to pop the oldest element without blocking.
    pub fn try_pop(&self) -> Option<T> {
        let head = self.inner.head.0.load(Ordering::Relaxed);
        let tail = self.inner.tail.0.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let slot = head & self.inner.mask;
        // SAFETY: `head != tail` with Acquire ordering guarantees the producer has
        // finished writing `value` into this slot, and this is the sole consumer.
        let value = unsafe { (*self.inner.buf[slot].get()).assume_init_read() };
        self.inner.head.0.store(head.wrapping_add(1), Ordering::Release);
        Some(value)
    }

    /// Approximate number of elements currently in the queue.
    pub fn len(&self) -> usize {
        let tail = self.inner.tail.0.load(Ordering::Acquire);
        let head = self.inner.head.0.load(Ordering::Relaxed);
        tail.wrapping_sub(head)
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
        if !align.is_power_of_two() {
            return None;
        }
        let rem = self.offset % align;
        let padding = if rem == 0 { 0 } else { align - rem };
        let start = self.offset.checked_add(padding)?;
        let end = start.checked_add(size)?;
        if end > self.buf.len() {
            return None;
        }
        self.offset = end;
        Some(start)
    }

    /// Returns a mutable slice over a previously allocated range.
    pub fn slice_mut(&mut self, offset: usize, size: usize) -> Option<&mut [u8]> {
        self.buf.get_mut(offset..offset.checked_add(size)?)
    }

    /// Resets the allocator cursor to zero in O(1).
    pub fn reset(&mut self) {
        self.offset = 0;
    }

    pub fn used(&self) -> usize {
        self.offset
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.offset)
    }
}
