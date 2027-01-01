#[test]
fn cuckoo_insert_get_update_remove() {
    let mut m = CuckooMap::new(4);
    for k in 0..500u64 { assert_eq!(m.insert(k, k * 3), None); }
    assert_eq!(m.len(), 500);
    for k in 0..500u64 { assert_eq!(m.get(k), Some(k * 3)); }
    assert_eq!(m.insert(300, 99), Some(900));
    assert_eq!(m.get(300), Some(99));
    for k in 0..250u64 { assert_eq!(m.remove(k), Some(k * 3)); }
    for k in 0..250u64 { assert_eq!(m.get(k), None); }
    for k in 250..500u64 { assert!(m.get(k).is_some()); }
    assert_eq!(m.len(), 250);
}

#[test]
fn hopscotch_handles_load_and_rehash() {
    let mut m = HopscotchMap::new(64);
    for k in 0..1000u64 { m.insert(k, k ^ 0x55aa); }
    assert_eq!(m.len(), 1000);
    for k in 0..1000u64 { assert_eq!(m.get(k), Some(k ^ 0x55aa)); }
    assert_eq!(m.insert(42, 1), Some(42 ^ 0x55aa));
    assert_eq!(m.remove(42), Some(1));
    assert_eq!(m.get(42), None);
}

#[test]
fn missing_keys_and_determinism() {
    let mut a = CuckooMap::new(8);
    let mut b = HopscotchMap::new(64);
    for k in (0..200u64).step_by(3) { a.insert(k, k + 1); b.insert(k, k + 1); }
    for k in 0..200u64 {
        assert_eq!(a.get(k), if k % 3 == 0 { Some(k + 1) } else { None });
        assert_eq!(b.get(k), if k % 3 == 0 { Some(k + 1) } else { None });
    }
}
