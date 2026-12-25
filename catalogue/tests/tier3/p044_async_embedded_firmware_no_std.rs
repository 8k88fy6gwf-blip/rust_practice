#[test]
fn ring_buffer_fifo_and_capacity_enforcement() {
    let mut rb = RingBuffer::<u16, 3>::new();
    assert!(rb.is_empty());
    assert_eq!(rb.capacity(), 3);
    assert_eq!(rb.push(10), Ok(()));
    assert_eq!(rb.push(20), Ok(()));
    assert_eq!(rb.push(30), Ok(()));
    assert!(rb.is_full());
    assert_eq!(rb.push(40), Err(40));
    assert_eq!(rb.peek(), Some(&10));
    assert_eq!(rb.pop(), Some(10));
    assert_eq!(rb.pop(), Some(20));
    assert_eq!(rb.pop(), Some(30));
    assert_eq!(rb.pop(), None);
}

#[test]
fn ring_buffer_wraps_around_cleanly() {
    let mut rb = RingBuffer::<i32, 4>::new();
    for i in 0..3 {
        rb.push(i).unwrap();
    }
    assert_eq!(rb.pop(), Some(0));
    assert_eq!(rb.pop(), Some(1));
    rb.push(3).unwrap();
    rb.push(4).unwrap();
    rb.push(5).unwrap();
    assert!(rb.is_full());
    assert_eq!(rb.pop(), Some(2));
    assert_eq!(rb.pop(), Some(3));
    assert_eq!(rb.pop(), Some(4));
    assert_eq!(rb.pop(), Some(5));
}

#[test]
fn moving_average_tracks_wrapped_samples() {
    let mut rb = RingBuffer::<f32, 3>::new();
    assert_eq!(moving_average(&rb), None);
    rb.push(10.0).unwrap();
    rb.push(20.0).unwrap();
    rb.push(30.0).unwrap();
    assert!((moving_average(&rb).unwrap() - 20.0).abs() < 1e-6);
    rb.pop();
    rb.push(40.0).unwrap();
    assert!((moving_average(&rb).unwrap() - 30.0).abs() < 1e-6);
}

#[test]
fn clear_resets_buffer() {
    let mut rb = RingBuffer::<u8, 2>::new();
    rb.push(7).unwrap();
    rb.clear();
    assert!(rb.is_empty());
    assert_eq!(rb.len(), 0);
    assert_eq!(rb.pop(), None);
}
