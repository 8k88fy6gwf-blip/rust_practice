#[test]
fn bloom_has_no_false_negatives_and_low_false_positives() {
    let mut b = BloomFilter::new(1000, 12);
    for k in 0..500u64 { b.insert(k); }
    for k in 0..500u64 { assert!(b.contains(k)); }
    let fpos = (10_000..11_000u64).filter(|&k| b.contains(k)).count();
    assert!(fpos < 60, "false positives {fpos}");
    assert!(b.bit_count() > 0 && b.inserted == 500);
}

#[test]
fn bloom_merge_is_union() {
    let mut a = BloomFilter::new(200, 10);
    let mut b = BloomFilter::new(200, 10);
    for k in 0..100 { a.insert(k); }
    for k in 100..200 { b.insert(k); }
    assert!(!a.contains(150));
    assert!(a.merge(&b));
    for k in 0..200 { assert!(a.contains(k)); }
    let other = BloomFilter::new(50, 10);
    assert!(!a.merge(&other));
}

#[test]
fn cuckoo_insert_lookup_remove_and_fingerprints() {
    let mut cf = CuckooFilter::new(100);
    for k in 0..60u64 { assert!(cf.insert(k * 7919 + 3)); }
    assert_eq!(cf.len, 60);
    for k in 0..60u64 { assert!(cf.contains(k * 7919 + 3)); }
    assert!(cf.remove(3 + 10 * 7919));
    assert!(!cf.contains(3 + 10 * 7919));
    assert!(!cf.remove(123_456_789));
    let empty = CuckooFilter::new(16);
    assert!(!empty.contains(5));
    assert!(empty.bucket_count() >= 8);
}
