#[test]
fn empty_and_single_insert_update() {
    let mut map = AvlMap::new();
    assert!(map.is_empty());
    assert_eq!(map.height(), 0);
    assert!(map.check_invariants());

    assert_eq!(map.insert(10, "a"), None);
    assert_eq!(map.len(), 1);
    assert_eq!(map.height(), 1);
    assert_eq!(map.get(&10), Some(&"a"));
    assert_eq!(map.insert(10, "b"), Some("a"));
    assert_eq!(map.len(), 1);
    assert_eq!(map.get(&10), Some(&"b"));
    assert!(map.check_invariants());
}

#[test]
fn ascending_inserts_stay_logarithmic() {
    let mut map = AvlMap::new();
    let n = 1024;
    for i in 0..n {
        map.insert(i, i * 2);
    }
    assert_eq!(map.len(), n as usize);
    assert!(map.check_invariants());
    // AVL worst-case height bound: h <= 1.44 * log2(n + 2)
    let bound = (1.44 * ((n + 2) as f64).log2()).ceil() as usize;
    assert!(map.height() <= bound, "height {} > bound {}", map.height(), bound);
    assert!(map.contains_key(&512));
    assert!(!map.contains_key(&2000));
}

#[test]
fn descending_and_zigzag_trigger_all_rotations() {
    let mut map = AvlMap::new();
    // Triggers LL, RR, LR, RL rotations.
    for k in [30, 20, 10, 40, 50, 25, 22, 27, 45, 42, 48] {
        map.insert(k, k);
        assert!(map.check_invariants());
    }
    let keys: Vec<i32> = map.in_order().into_iter().map(|(&k, _)| k).collect();
    assert_eq!(keys, vec![10, 20, 22, 25, 27, 30, 40, 42, 45, 48, 50]);
}

#[test]
fn pseudo_random_sequence_preserves_order() {
    let mut map = AvlMap::new();
    let mut x = 123456789u64;
    let mut expected = std::collections::BTreeMap::new();
    for i in 0..300 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let key = (x >> 48) as i32;
        map.insert(key, i);
        expected.insert(key, i);
    }
    assert!(map.check_invariants());
    assert_eq!(map.len(), expected.len());
    let actual: Vec<(i32, i32)> = map.in_order().into_iter().map(|(&k, &v)| (k, v)).collect();
    let exp: Vec<(i32, i32)> = expected.into_iter().collect();
    assert_eq!(actual, exp);
}
