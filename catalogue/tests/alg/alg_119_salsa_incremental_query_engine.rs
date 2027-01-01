use super::*;

#[test]
fn memoizes_and_invalidates_only_on_input_change() {
    let mut e = IncrementalEngine::new();
    e.set_input("x", 10);
    let a = e.memoize("double", &["x"], |eng| eng.input("x") * 2);
    assert_eq!(a, 20);
    assert_eq!(e.recomputations, 1);
    assert_eq!(e.memoize("double", &["x"], |_| panic!("must not recompute")), 20);
    assert_eq!(e.recomputations, 1);
    assert!(!e.set_input("x", 10), "unchanged input does not bump revision");
    assert_eq!(e.memoize("double", &["x"], |_| panic!("must not recompute")), 20);
    assert!(e.set_input("y", 5));
    assert_eq!(e.memoize("double", &["x"], |_| panic!("unrelated input")), 20);
    assert!(e.set_input("x", 15));
    assert!(e.is_dirty("double"));
    assert_eq!(e.memoize("double", &["x"], |eng| eng.input("x") * 2), 30);
    assert_eq!(e.recomputations, 2);
    assert_eq!(e.cached("double"), Some(30));
    assert!(!e.is_dirty("double"));
}

#[test]
fn dirty_propagates_through_query_dependencies() {
    let mut e = IncrementalEngine::new();
    e.set_input("x", 3);
    assert_eq!(e.memoize("double", &["x"], |eng| eng.input("x") * 2), 6);
    assert_eq!(e.memoize("quad", &["double"], |eng| eng.cached("double").unwrap() * 2), 12);
    assert_eq!(e.recomputations, 2);
    assert_eq!(e.memoize("quad", &["double"], |_| panic!("cached")), 12);
    e.set_input("x", 7);
    assert!(e.is_dirty("double") && e.is_dirty("quad"));
    assert_eq!(e.memoize("double", &["x"], |eng| eng.input("x") * 2), 14);
    assert_eq!(e.memoize("quad", &["double"], |eng| eng.cached("double").unwrap() * 2), 28);
    assert_eq!(e.recomputations, 4);
}

#[test]
fn backdating_keeps_version_when_value_unchanged() {
    let mut e = IncrementalEngine::new();
    e.set_input("n", 2);
    assert_eq!(e.memoize("parity", &["n"], |eng| eng.input("n") % 2), 0);
    let v1 = e.version_of("parity").unwrap();
    e.set_input("n", 4);
    assert!(e.is_dirty("parity"));
    assert_eq!(e.memoize("parity", &["n"], |eng| eng.input("n") % 2), 0);
    assert_eq!(e.version_of("parity"), Some(v1), "same value backdates version");
    assert_eq!(e.version_of("missing"), None);
    e.clear();
    assert_eq!(e.cached("parity"), None);
}
