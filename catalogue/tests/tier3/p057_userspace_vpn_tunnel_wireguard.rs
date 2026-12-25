#[test]
fn accepts_zero_once_and_rejects_duplicate() {
    let mut w = ReplayWindow::new();
    assert!(w.check_and_record(0));
    assert!(!w.check_and_record(0));
    assert_eq!(w.max_seq(), 0);
}

#[test]
fn accepts_out_of_order_within_64_packet_window() {
    let mut w = ReplayWindow::new();
    assert!(w.check_and_record(10));
    assert!(w.check_and_record(5));
    assert!(w.check_and_record(9));
    assert!(!w.check_and_record(5));
    assert!(!w.check_and_record(10));
    assert!(w.check_and_record(64));
    assert!(w.check_and_record(1)); // diff = 63, still in window
    assert!(!w.check_and_record(0)); // diff = 64, expired
}

#[test]
fn large_jump_shifts_entire_window() {
    let mut w = ReplayWindow::new();
    assert!(w.check_and_record(1));
    assert!(w.check_and_record(200));
    assert_eq!(w.max_seq(), 200);
    assert!(!w.check_and_record(136)); // diff = 64
    assert!(w.check_and_record(137)); // diff = 63
    assert!(!w.check_and_record(137));
}
