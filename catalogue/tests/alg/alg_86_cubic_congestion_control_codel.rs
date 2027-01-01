#[test]
fn cubic_growth_k_and_multiplicative_decrease() {
    let mut cc = Cubic::new(100.0);
    cc.on_loss();
    assert!((cc.cwnd - 70.0).abs() < 1e-9);
    assert!((cc.w_max - 100.0).abs() < 1e-9);
    assert!(cc.k > 0.0);
    let w_at_k = cubic_window(cc.w_max, cc.k, cc.k, cc.c);
    assert!((w_at_k - 100.0).abs() < 1e-9);
    let w_after = cubic_window(cc.w_max, cc.k, cc.k + 2.0, cc.c);
    assert!(w_after > w_at_k);
    let mut w = cc.cwnd;
    for step in 1..=40 {
        let next = cc.on_ack(step as f64 * 0.2, 1.0);
        assert!(next >= w - 1e-6, "window shrank from {w} to {next}");
        w = next;
    }
    assert!(w > cc.w_max, "window should exceed w_max after k: {w}");
}

#[test]
fn tcp_friendly_region_and_loss_decreases_window() {
    let mut a = Cubic::new(50.0);
    let before = a.cwnd;
    a.on_loss();
    assert!(a.cwnd < before);
    assert!(a.tcp_friendly_alpha() > 0.0);
    let mut b = Cubic::new(50.0);
    let mut prev = b.cwnd;
    for i in 1..50 { let w = b.on_ack(i as f64 * 0.02, 1.0); assert!(w >= prev - 1e-9); prev = w; }
    assert!(prev > 50.0);
    assert!(cubic_k(100.0, 0.7, 0.4) > 0.0);
}

#[test]
fn codel_drops_under_persistent_backlog_but_not_sparse_traffic() {
    let mut aqm = CoDel::new(5.0, 100.0);
    let mut drops = 0usize;
    let mut drop_times = Vec::new();
    for t in (0..600).step_by(10) {
        if aqm.update(t as f64, 100.0) {
            drops += 1;
            drop_times.push(t);
        }
    }
    assert!(aqm.dropping);
    assert!(drops >= 4, "drops {drops}");
    assert!(drop_times[0] >= 100);
    let first_gap = drop_times[1] - drop_times[0];
    let last_gap = drop_times[drop_times.len() - 1] - drop_times[drop_times.len() - 2];
    assert!(last_gap <= first_gap, "drops should accelerate: {first_gap} -> {last_gap}");
    let mut sparse = CoDel::new(5.0, 100.0);
    for t in (0..600).step_by(10) {
        assert!(!sparse.update(t as f64, 1.0));
    }
    assert_eq!(sparse.count, 0);
    // A long sparse gap resets dropping state.
    let mut intermittent = CoDel::new(5.0, 100.0);
    for t in (0..250).step_by(10) { intermittent.update(t as f64, 50.0); }
    assert!(!intermittent.update(260.0, 1.0));
    assert!(!intermittent.dropping);
}
