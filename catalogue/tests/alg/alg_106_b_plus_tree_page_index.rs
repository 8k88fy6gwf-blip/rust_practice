use std::collections::BTreeMap;

#[test]
fn inserts_and_queries_match_btreemap() {
    let mut tree = BPlusTree::with_order(4);
    let mut map = BTreeMap::new();
    let mut x = 7u64;
    for i in 0..400 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let k = ((x >> 33) % 150) as i64 - 75;
        tree.insert(k, i as i64);
        map.insert(k, i as i64);
    }
    assert!(tree.splits > 10);
    assert!(tree.page_count() > 20);
    assert!(tree.height() >= 2);
    for &k in map.keys() { assert_eq!(tree.get(k), map.get(&k).copied()); }
    assert_eq!(tree.all_pairs(), map.into_iter().collect::<Vec<_>>());
}

#[test]
fn range_scans_span_leaves() {
    let mut tree = BPlusTree::with_order(3);
    for i in (0..100).rev() { tree.insert(i, i * i); }
    let r = tree.range(10, 25);
    assert_eq!(r.len(), 15);
    assert_eq!(r.first(), Some(&(10, 100)));
    assert_eq!(r.last(), Some(&(24, 576)));
    assert!(r.windows(2).all(|w| w[0].0 < w[1].0));
    assert!(tree.range(50, 50).is_empty());
    assert!(tree.range(100, 200).is_empty());
}

#[test]
fn duplicate_keys_update_values_and_empty_tree() {
    let mut tree = BPlusTree::new();
    assert_eq!(tree.get(1), None);
    tree.insert(1, 10);
    tree.insert(1, 20);
    assert_eq!(tree.get(1), Some(20));
    assert_eq!(tree.all_pairs(), vec![(1, 20)]);
    assert_eq!(tree.height(), 1);
}
