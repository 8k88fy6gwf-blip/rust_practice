#[test]
fn linear_counting_on_small_cardinality() {
    let mut h = HyperLogLog::new(10); // 1024 registers
    for i in 0..40u64 { h.add(&format!("k{i}").into_bytes()); }
    let est = h.estimate();
    assert!((est - 40.0).abs() <= 4.0, "estimate {est}");
}

#[test]
fn duplicates_do_not_increase_estimate() {
    let mut h = HyperLogLog::new(12);
    for _ in 0..100 { h.add(b"same-key"); }
    assert!(h.estimate() < 2.0, "got {}", h.estimate());
}

#[test]
fn large_distinct_set_accuracy_and_merge() {
    let mut a = HyperLogLog::new(12);
    let mut b = HyperLogLog::new(12);
    for i in 0..20_000u64 { a.add(&i.to_le_bytes()); }
    for i in 15_000..35_000u64 { b.add(&i.to_le_bytes()); }
    let ea = a.estimate();
    assert!((ea - 20_000.0).abs() / 20_000.0 < 0.12, "a={ea}");
    a.merge(&b);
    let em = a.estimate();
    assert!((em - 35_000.0).abs() / 35_000.0 < 0.12, "merged={em}");
}

#[test]
fn hash_entry_point_matches_byte_entry_point() {
    let mut a = HyperLogLog::new(8);
    let mut b = HyperLogLog::new(8);
    a.add(b"hello");
    let hash = fnv1a(b"hello");
    b.add_hash(hash);
    assert_eq!(a.estimate(), b.estimate());
    assert_eq!(a.register_count(), 256);
}
