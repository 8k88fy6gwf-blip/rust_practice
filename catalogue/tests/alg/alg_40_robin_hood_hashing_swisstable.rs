#[test]
fn insert_get_overwrite_and_remove() {
    let mut map = RobinHoodMap::new();
    assert!(map.is_empty());
    assert_eq!(map.insert("a", 1), None);
    assert_eq!(map.insert("b", 2), None);
    assert_eq!(map.insert("a", 10), Some(1));
    assert_eq!(map.len(), 2);
    assert_eq!(map.get("a"), Some(&10));
    assert_eq!(map.get("b"), Some(&2));
    assert_eq!(map.get("missing"), None);
    assert_eq!(map.remove("a"), Some(10));
    assert_eq!(map.get("a"), None);
    assert_eq!(map.len(), 1);
}

#[test]
fn backward_shift_delete_preserves_lookup_chains_under_heavy_load() {
    let mut map = RobinHoodMap::new();
    let n = 500usize;
    for i in 0..n {
        assert_eq!(map.insert(i, i * 3), None);
    }
    assert_eq!(map.len(), n);

    for i in (0..n).step_by(2) {
        assert_eq!(map.remove(&i), Some(i * 3));
        assert_eq!(map.get(&i), None);
    }
    assert_eq!(map.len(), n / 2);

    for i in 0..n {
        if i % 2 == 0 {
            assert_eq!(map.get(&i), None);
        } else {
            assert_eq!(map.get(&i), Some(&(i * 3)));
        }
    }
}

#[test]
fn removing_missing_key_is_noop() {
    let mut map: RobinHoodMap<String, i32> = RobinHoodMap::new();
    assert_eq!(map.remove("ghost"), None);
    map.insert("k".into(), 7);
    assert_eq!(map.remove("ghost"), None);
    assert_eq!(map.get("k"), Some(&7));
}
