use std::collections::BTreeSet;

#[test]
fn treap_matches_btree_set_oracle() {
    let mut t = Treap::new();
    let mut set = BTreeSet::new();
    let mut state = 123u64;
    for _ in 0..600 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let key = ((state >> 33) % 200) as i64 - 100;
        if state & 1 == 0 { t.insert(key); set.insert(key); } else { t.remove(key); set.remove(&key); }
    }
    let expect: Vec<i64> = set.iter().copied().collect();
    assert_eq!(t.inorder(), expect);
    assert_eq!(t.len(), expect.len());
    for (i, &v) in expect.iter().enumerate() { assert_eq!(t.kth(i), Some(v)); }
    assert_eq!(t.kth(expect.len()), None);
    assert_eq!(t.range_sum(-20, 30), expect.iter().filter(|&&x| x >= -20 && x < 30).sum::<i64>());
    assert!(t.contains(expect[0]));
    assert!(!t.insert(expect[0]));
}

#[test]
fn splay_tree_operations_and_rotations() {
    let mut s = SplayTree::new();
    for k in [5, 2, 8, 1, 3, 7, 9, 4] { assert!(s.insert(k)); }
    assert!(!s.insert(5));
    assert_eq!(s.inorder(), vec![1, 2, 3, 4, 5, 7, 8, 9]);
    for k in [1, 3, 5, 7, 9, 4] { assert!(s.contains(k)); }
    assert!(s.rotations > 0);
    assert!(s.remove(2));
    assert!(!s.remove(2));
    assert!(!s.contains(2));
    assert!(s.remove(5));
    assert!(s.remove(8));
    assert_eq!(s.inorder(), vec![1, 3, 4, 7, 9]);
}

#[test]
fn persistent_segment_tree_versions_are_isolated() {
    let mut pst = PersistentSegTree::new(16);
    let r0 = pst.zero_root();
    let r1 = pst.update(r0, 2, 5);
    let r2 = pst.update(r1, 2, 3);
    let r3 = pst.update(r2, 10, -4);
    assert_eq!(pst.point(r0, 2), 0);
    assert_eq!(pst.point(r1, 2), 5);
    assert_eq!(pst.point(r2, 2), 8);
    assert_eq!(pst.point(r3, 2), 8);
    assert_eq!(pst.point(r3, 10), -4);
    assert_eq!(pst.point(r2, 10), 0);
    assert_eq!(pst.range_sum(r3, 0, 16), 4);
    assert_eq!(pst.range_sum(r2, 0, 5), 8);
    assert_eq!(pst.range_sum(r1, 10, 12), 0);
}
