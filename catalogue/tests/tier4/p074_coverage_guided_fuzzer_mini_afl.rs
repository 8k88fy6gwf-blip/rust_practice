#[test]
fn afl_hit_count_bucketing() {
    assert_eq!(classify_hit_count(0), 0);
    assert_eq!(classify_hit_count(1), 1);
    assert_eq!(classify_hit_count(2), 2);
    assert_eq!(classify_hit_count(3), 4);
    assert_eq!(classify_hit_count(5), 8);
    assert_eq!(classify_hit_count(15), 16);
    assert_eq!(classify_hit_count(20), 32);
    assert_eq!(classify_hit_count(100), 64);
    assert_eq!(classify_hit_count(255), 128);
}

#[test]
fn edge_index_is_directional() {
    let ab = edge_index(0x10, 0x20, 65536);
    let ba = edge_index(0x20, 0x10, 65536);
    assert_ne!(ab, ba);
    assert!(ab < 65536);
}

#[test]
fn tracker_detects_new_edge_bucket_and_repeat() {
    let mut tracker = CoverageTracker::new(8);
    let mut trace = [0u8; 8];
    trace[2] = 1;
    assert_eq!(tracker.observe(&trace), Novelty::NewEdge);
    assert_eq!(tracker.covered_edges(), 1);
    assert!((tracker.coverage_pct() - 12.5).abs() < 1e-6);

    // Repeating same trace yields None.
    assert_eq!(tracker.observe(&trace), Novelty::None);

    // Higher hit count in new bucket yields NewBucket.
    trace[2] = 5;
    assert_eq!(tracker.observe(&trace), Novelty::NewBucket);
    assert_eq!(tracker.covered_edges(), 1);

    // Different count within same bucket (4..=7) yields None.
    trace[2] = 6;
    assert_eq!(tracker.observe(&trace), Novelty::None);
}

#[test]
fn mutate_xor_flips_expected_byte() {
    assert_eq!(mutate_xor_byte(b"abcd", 5, 0xFF), vec![b'a', b'b' ^ 0xFF, b'c', b'd']);
    assert_eq!(mutate_xor_byte(&[], 0, 0xFF), Vec::<u8>::new());
}
