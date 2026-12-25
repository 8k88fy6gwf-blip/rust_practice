//! Project 0.15: Generic Stack, Queue & Ring Buffer Library.
//!
//! Implement generic LIFO `Stack<T>`, FIFO `Queue<T>`, and fixed-capacity
//! `RingBuffer<T>` collections from scratch using `std` only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        todo!()
    }
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, value: T) {
        let _ = value;
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queue<T> {
    front: Vec<T>,
    back: Vec<T>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        todo!()
    }
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        todo!()
    }
    pub fn enqueue(&mut self, value: T) {
        let _ = value;
        todo!()
    }
    pub fn dequeue(&mut self) -> Option<T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct RingBuffer<T> {
    buf: Vec<Option<T>>,
    head: usize,
    tail: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        let _ = capacity;
        todo!()
    }
    pub fn capacity(&self) -> usize {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
    pub fn is_full(&self) -> bool {
        todo!()
    }
    /// Push a value; returns `Err(value)` if the buffer is full or capacity is 0.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
}

impl<T> IntoIterator for RingBuffer<T> {
    type Item = T;
    type IntoIter = RingBufferIntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

pub struct RingBufferIntoIter<T> {
    inner: RingBuffer<T>,
}

impl<T> Iterator for RingBufferIntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
