#[test]
fn flush_get_overwrite_and_tombstone() {
    let mut lsm = LsmEngine::new(3);
    lsm.put(1, 10); lsm.put(2, 20); lsm.put(1, 11);
    assert!(lsm.runs.is_empty());
    lsm.put(3, 30); // triggers flush
    assert_eq!(lsm.runs.len(), 1);
    assert_eq!(lsm.get(1), Some(11));
    lsm.delete(2);
    assert_eq!(lsm.get(2), None);
    lsm.flush();
    assert_eq!(lsm.get(2), None);
    assert_eq!(lsm.scan(0, 10), vec![(1, 11), (3, 30)]);
}

#[test]
fn compaction_merges_newest_wins_and_removes_tombstones() {
    let mut lsm = LsmEngine::new(20);
    lsm.put(1, 1); lsm.flush();
    lsm.put(1, 2); lsm.put(5, 50); lsm.flush();
    lsm.delete(5); lsm.flush();
    assert_eq!(lsm.get(1), Some(2));
    assert_eq!(lsm.get(5), None);
    lsm.compact_all();
    assert_eq!(lsm.runs.len(), 1);
    assert_eq!(lsm.runs[0].entries, vec![(1, Some(2))]);
    assert_eq!(lsm.get(5), None);
    assert_eq!(lsm.scan(0, 10), vec![(1, 2)]);
}

#[test]
fn bloom_filter_has_no_false_negatives() {
    let mut bf = BloomFilter::new(100);
    for k in 0..50 { bf.insert(k); }
    for k in 0..50 { assert!(bf.might_contain(k)); }
    assert!(!bloom_all_set(&bf, 1000));
    let mut lsm = LsmEngine::new(2);
    lsm.put(42, 1); lsm.flush();
    assert_eq!(lsm.get(42), Some(1));
    assert_eq!(lsm.get(999_999), None);
}
fn bloom_all_set(bf: &BloomFilter, key: i64) -> bool { bf.might_contain(key) }
