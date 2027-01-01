#[test]
fn vector_clock_ordering_and_concurrency() {
    let mut a = VectorClock::new(3);
    let mut b = VectorClock::new(3);
    a.tick(0);
    b.tick(1);
    assert!(a.concurrent(&b));
    b.merge(&a);
    assert!(a.happens_before(&b));
    assert!(!b.happens_before(&a));
    assert!(!a.concurrent(&b));
    b.tick(2);
    assert!(a.happens_before(&b));
    assert_eq!(b.get(1), 1);
}

#[test]
fn causal_broadcast_defers_messages_until_dependencies() {
    let mut cb = CausalBroadcast::new(3);
    let (c1, m1) = cb.broadcast(0, "m1");
    let (c2, m2) = cb.broadcast(0, "m2");
    // m2 depends causally on m1.
    assert!(cb.receive(1, 0, c2, m2.clone()).is_empty());
    assert_eq!(cb.pending_count(), 1);
    let delivered = cb.receive(1, 0, c1, m1);
    assert_eq!(delivered.len(), 2);
    assert_eq!(delivered[0].1, "m1");
    assert_eq!(delivered[1].1, "m2");
    assert_eq!(cb.pending_count(), 0);
}

#[test]
fn concurrent_messages_deliver_in_any_order_and_sorting_works() {
    let mut cb = CausalBroadcast::new(2);
    let (c1, m1) = cb.broadcast(0, "a");
    let (c2, m2) = cb.broadcast(1, "b");
    let d1 = cb.receive(0, 1, c2.clone(), m2);
    let d2 = cb.receive(1, 0, c1.clone(), m1);
    assert_eq!(d1.len(), 1);
    assert_eq!(d2.len(), 1);
    let events = vec![(0, c1), (1, c2)];
    let order = topological_sort_causal(&events).unwrap();
    assert_eq!(order.len(), 2);
    assert_eq!(cb.delivered_count(0), 1);
}
