#[test]
fn minhash_estimates_jaccard_accuracy() {
    let a: Vec<u64> = (1..=100).collect();
    let b: Vec<u64> = (51..=150).collect();
    let exact = jaccard_sets(&a, &b);
    assert!((exact - 50.0 / 150.0).abs() < 1e-12);
    let sa = minhash_signature(&a, 512);
    let sb = minhash_signature(&b, 512);
    let est = estimate_jaccard(&sa, &sb);
    assert!((est - exact).abs() < 0.08, "est={est} exact={exact}");
    assert_eq!(estimate_jaccard(&sa, &sa), 1.0);
}

#[test]
fn simhash_similarity_and_band_index() {
    let base: Vec<u64> = (0..200u64).map(|i| i * 131 + 7).collect();
    let mut near = base.clone();
    near[0] = 9999; near[1] = 12345;
    let h1 = simhash64(&base);
    let h2 = simhash64(&near);
    let unrelated = simhash64(&(1000..1200).map(|i| i * 977).collect::<Vec<_>>());
    assert_eq!(hamming_distance(h1, h1), 0);
    assert!(hamming_distance(h1, h2) < hamming_distance(h1, unrelated));
    let mut idx = SimHashIndex::new(4, 16);
    idx.insert(10, h1);
    idx.insert(20, unrelated);
    let cands = idx.query(h2, 24);
    assert!(cands.contains(&10));
}

#[test]
fn stable_hash_helper_is_deterministic() {
    assert_eq!(fnv1a(b"abc"), fnv1a(b"abc"));
    assert_ne!(fnv1a(b"abc"), fnv1a(b"abd"));
    let a = minhash_signature(&[1, 2, 3], 16);
    let b = minhash_signature(&[3, 2, 1, 2], 16);
    assert_eq!(a, b);
}
