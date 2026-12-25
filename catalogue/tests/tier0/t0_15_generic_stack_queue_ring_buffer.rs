#[test]
fn stack_is_lifo() {
    let mut s: Stack<i32> = Stack::default();
    assert!(s.is_empty());
    s.push(1);
    s.push(2);
    assert_eq!(s.peek(), Some(&2));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.pop(), Some(1));
    assert_eq!(s.pop(), None);
}

#[test]
fn queue_is_fifo_across_transfers() {
    let mut q = Queue::new();
    q.enqueue("a");
    q.enqueue("b");
    assert_eq!(q.dequeue(), Some("a"));
    q.enqueue("c");
    assert_eq!(q.len(), 2);
    assert_eq!(q.dequeue(), Some("b"));
    assert_eq!(q.dequeue(), Some("c"));
    assert!(q.is_empty());
}

#[test]
fn ring_buffer_wraps_and_respects_capacity() {
    let mut rb = RingBuffer::with_capacity(3);
    assert_eq!(rb.push(1), Ok(()));
    assert_eq!(rb.push(2), Ok(()));
    assert_eq!(rb.push(3), Ok(()));
    assert!(rb.is_full());
    assert_eq!(rb.push(4), Err(4));

    assert_eq!(rb.pop(), Some(1));
    assert_eq!(rb.push(4), Ok(()));
    let collected: Vec<i32> = rb.into_iter().collect();
    assert_eq!(collected, vec![2, 3, 4]);
}

#[test]
fn zero_capacity_ring_buffer() {
    let mut rb: RingBuffer<u8> = RingBuffer::with_capacity(0);
    assert!(rb.is_empty() && rb.is_full());
    assert_eq!(rb.push(7), Err(7));
    assert_eq!(rb.pop(), None);
}
