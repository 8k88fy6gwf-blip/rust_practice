#[test]
fn count_min_never_underestimates_exact_counts() {
    let mut cms = CountMinSketch::new(64, 4);
    let freq = [(b"a".as_slice(), 50u32), (b"b".as_slice(), 30), (b"c".as_slice(), 7)];
    for (item, n) in freq { for _ in 0..n { cms.add(item, 1); } }
    for (item, n) in freq {
        let e = cms.estimate(item);
        assert!(e >= n, "{item:?}: {e} < {n}");
        assert!(e <= n + 30, "estimate too loose: {e} vs {n}");
    }
    assert_eq!(cms.estimate(b"missing"), 0);
}

#[test]
fn misra_gries_finds_heavy_hitters() {
    let mut mg = MisraGries::new(4);
    for _ in 0..100 { mg.add(b"heavy"); }
    for i in 0..30u8 { mg.add(&[b'x', i % 7]); }
    let cands = mg.candidates();
    let heavy = mg.estimate_lower_bound(super::fnv1a(b"heavy"));
    assert!(heavy >= 60, "heavy lower bound {heavy}");
    assert!(!cands.is_empty());
    assert_eq!(mg.processed(), 130);
}

#[test]
fn deterministic_and_bounded_counters() {
    let mut a = CountMinSketch::new(8, 3);
    let mut b = CountMinSketch::new(8, 3);
    for i in 0..500u64 { a.add(&i.to_le_bytes(), 2); b.add(&i.to_le_bytes(), 2); }
    for i in 0..500u64 { assert_eq!(a.estimate(&i.to_le_bytes()), b.estimate(&i.to_le_bytes())); }
    let mut mg = MisraGries::new(3);
    for i in 0..1000u64 { mg.add(&(i % 17).to_le_bytes()); }
    assert!(mg.candidates().len() <= 3);
}
