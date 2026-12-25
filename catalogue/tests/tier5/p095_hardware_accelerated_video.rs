#[test]
fn reorders_out_of_order_b_frames() {
    let mut buf = PtsReorderBuffer::new(2);
    // Decode order: I(0), P(30), B(10), B(20)
    assert!(buf.push(0, "I0"));
    assert_eq!(buf.pop_ready(), None);
    assert!(buf.push(30, "P30"));
    assert_eq!(buf.pop_ready(), None);
    assert!(buf.push(10, "B10"));
    assert_eq!(buf.pop_ready(), Some((0, "I0")));
    assert!(buf.push(20, "B20"));
    assert_eq!(buf.pop_ready(), Some((10, "B10")));
    assert_eq!(buf.flush(), vec![(20, "B20"), (30, "P30")]);
    assert!(buf.is_empty());
}

#[test]
fn rejects_duplicate_and_stale_frames() {
    let mut buf = PtsReorderBuffer::new(0);
    assert!(buf.push(100, 'a'));
    assert!(!buf.push(100, 'b'));
    assert_eq!(buf.pop_ready(), Some((100, 'a')));
    assert!(!buf.push(99, 'c'));
    assert!(!buf.push(100, 'd'));
    assert!(buf.push(101, 'e'));
    assert_eq!(buf.len(), 1);
}

#[test]
fn flush_on_empty_is_empty() {
    let mut buf: PtsReorderBuffer<i32> = PtsReorderBuffer::new(3);
    assert!(buf.flush().is_empty());
    assert!(buf.is_empty());
}
