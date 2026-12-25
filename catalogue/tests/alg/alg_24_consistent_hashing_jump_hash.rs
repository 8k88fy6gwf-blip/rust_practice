#[test]
fn jump_hash_monotonicity_and_minimal_disruption() {
    let mut moved = 0usize;
    let keys = 10_000u64;
    for k in 0..keys {
        let a = jump_consistent_hash(k, 10);
        let b = jump_consistent_hash(k, 11);
        assert!((0..10).contains(&a));
        assert!((0..11).contains(&b));
        if b != a {
            assert_eq!(b, 10, "moved keys must only jump to the new bucket");
            moved += 1;
        }
    }
    let ratio = moved as f64 / keys as f64;
    assert!((ratio - 1.0 / 11.0).abs() < 0.02, "ratio was {ratio}");
}

#[test]
fn jump_hash_single_bucket_is_always_zero() {
    for k in [0, 1, 42, u64::MAX] {
        assert_eq!(jump_consistent_hash(k, 1), 0);
    }
}

#[test]
fn hash_ring_empty_add_remove_and_routing() {
    let mut ring = HashRing::new(64);
    assert_eq!(ring.get_node("user:1"), None);

    for n in ["node-a", "node-b", "node-c"] {
        ring.add_node(n);
    }
    assert_eq!(ring.vnode_count(), 192);

    let before: Vec<String> = (0..500)
        .map(|i| ring.get_node(&format!("k-{i}")).unwrap().to_string())
        .collect();

    ring.add_node("node-d");
    let mut moved = 0usize;
    for i in 0..500 {
        let after = ring.get_node(&format!("k-{i}")).unwrap();
        if after != before[i] {
            assert_eq!(after, "node-d");
            moved += 1;
        }
    }
    assert!(moved > 40 && moved < 220, "unexpected moved count: {moved}");

    ring.remove_node("node-d");
    assert_eq!(ring.vnode_count(), 192);
    for i in 0..500 {
        assert_eq!(ring.get_node(&format!("k-{i}")).unwrap(), before[i]);
    }
}
