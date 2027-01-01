#[test]
fn counters_converge_and_order_is_commutative() {
    let mut a = GCounter::new();
    let mut b = GCounter::new();
    a.increment("a", 5);
    b.increment("b", 3);
    let mut c = a.clone(); c.merge(&b);
    let mut d = b.clone(); d.merge(&a);
    assert_eq!(c.value(), 8);
    assert_eq!(c, d);
    a.merge(&c);
    assert_eq!(a.value(), 8, "idempotent merge");

    let mut p1 = PnCounter::new();
    let mut p2 = PnCounter::new();
    p1.increment("r1", 10); p1.decrement("r1", 4);
    p2.increment("r2", 2); p2.decrement("r2", 7);
    p1.merge(&p2);
    assert_eq!(p1.value(), 1);
}

#[test]
fn lww_register_tie_breaks_by_replica() {
    let mut r = LwwRegister::new(10, 5, "a");
    r.assign(20, 4, "z");
    assert_eq!(r.read(), 10);
    r.assign(30, 5, "z");
    assert_eq!(r.read(), 30);
    let other = LwwRegister::new(40, 5, "zz");
    r.merge(&other);
    assert_eq!(r.read(), 40);
    let later = LwwRegister::new(50, 6, "a");
    r.merge(&later);
    assert_eq!(r.read(), 50);
}

#[test]
fn or_set_concurrent_add_wins_and_remove_semantics() {
    let mut s1 = OrSet::new();
    let mut s2 = OrSet::new();
    s1.add("x", "r1:1");
    s2.add("y", "r2:1");
    let mut merged = s1.clone();
    merged.merge(&s2);
    assert_eq!(merged.elements(), ["x".to_string(), "y".to_string()].into_iter().collect());
    assert_eq!(merged.remove("x"), 1);
    assert!(!merged.contains("x"));
    assert!(!s1.contains("y"));
    s1.add("x", "r1:2");
    merged.merge(&s1);
    assert!(merged.contains("x"), "concurrent new add tag survives remove");
    assert_eq!(merged.remove("missing"), 0);
}
