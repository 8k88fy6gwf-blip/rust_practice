#[test]
fn in_order_stream_has_no_gaps() {
    let mut t = SeqTracker::with_initial(1);
    for seq in 1..=5 {
        assert_eq!(t.observe(seq), SeqStatus::InOrder);
    }
    assert!(t.is_complete());
    assert!(t.missing_ranges().is_empty());
}

#[test]
fn detects_and_recovers_out_of_order_gap() {
    let mut t = SeqTracker::new();
    assert_eq!(t.observe(10), SeqStatus::InOrder);
    assert_eq!(t.observe(11), SeqStatus::InOrder);
    assert_eq!(t.observe(15), SeqStatus::Gap { expected: 12, got: 15 });
    assert_eq!(t.missing_count(), 3);
    assert_eq!(t.missing_ranges(), vec![GapRange { start: 12, end: 14 }]);

    assert_eq!(t.observe(13), SeqStatus::OutOfOrderRecovered { got: 13 });
    assert_eq!(
        t.missing_ranges(),
        vec![GapRange { start: 12, end: 12 }, GapRange { start: 14, end: 14 }]
    );
    assert_eq!(t.observe(13), SeqStatus::Duplicate { got: 13 });
    assert_eq!(t.observe(12), SeqStatus::OutOfOrderRecovered { got: 12 });
    assert_eq!(t.observe(14), SeqStatus::OutOfOrderRecovered { got: 14 });
    assert!(t.is_complete());
}

#[test]
fn coalesces_multiple_disjoint_gaps() {
    let mut t = SeqTracker::with_initial(1);
    t.observe(1);
    t.observe(4); // missing 2..=3
    t.observe(5);
    t.observe(9); // missing 6..=8
    assert_eq!(
        t.missing_ranges(),
        vec![GapRange { start: 2, end: 3 }, GapRange { start: 6, end: 8 }]
    );
    assert_eq!(t.observe(5), SeqStatus::Duplicate { got: 5 });
}
