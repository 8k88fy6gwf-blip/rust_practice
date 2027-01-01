#[test]
fn reservoir_sampling_respects_capacity_and_seed() {
    let mut a = ReservoirSampler::new(20, 42);
    let mut b = ReservoirSampler::new(20, 42);
    let mut full = ReservoirSampler::new(5, 7);
    for i in 0..5 { full.push(i as f64); }
    assert_eq!(full.samples().len(), 5);
    for i in 0..1000 { a.push(i as f64); b.push(i as f64); }
    assert_eq!(a.samples(), b.samples());
    assert_eq!(a.samples().len(), 20);
    assert_eq!(a.seen(), 1000);
}

#[test]
fn t_digest_quantiles_track_distribution() {
    let mut td = TDigest::new(100.0);
    for i in 0..2000 { td.add((i as f64) / 1999.0); }
    let median = td.quantile(0.5);
    assert!((median - 0.5).abs() < 0.05, "median {median}");
    let q1 = td.quantile(0.25);
    assert!((q1 - 0.25).abs() < 0.08, "q1 {q1}");
    let q9 = td.quantile(0.9);
    assert!((q9 - 0.9).abs() < 0.05, "q9 {q9}");
    assert!(td.centroid_count() > 1 && td.centroid_count() < 1000, "centroids {}", td.centroid_count());
    assert!((td.total_weight() - 2000.0).abs() < 1e-9);
}

#[test]
fn merge_combines_distributions() {
    let mut a = TDigest::new(50.0);
    let mut b = TDigest::new(50.0);
    for i in 0..500 { a.add(i as f64); }
    for i in 500..1000 { b.add(i as f64); }
    a.merge(&b);
    let med = a.quantile(0.5);
    assert!((med - 500.0).abs() < 60.0, "merged median {med}");
    assert!((a.total_weight() - 1000.0).abs() < 1e-6);
}
