#[test]
fn separates_three_well_spaced_clusters() {
    let points = vec![
        vec![0.0, 0.0],
        vec![0.2, 0.1],
        vec![-0.1, 0.2],
        vec![10.0, 0.0],
        vec![10.1, -0.2],
        vec![9.9, 0.1],
        vec![5.0, 10.0],
        vec![5.1, 10.2],
        vec![4.9, 9.8],
    ];
    let res = kmeans(&points, 3, 50, 42);
    assert_eq!(res.centroids.len(), 3);
    assert!(res.inertia < 1.0, "expected tight clusters, got inertia {}", res.inertia);

    // Points within each triple share a label, triples have distinct labels.
    assert_eq!(res.labels[0], res.labels[1]);
    assert_eq!(res.labels[1], res.labels[2]);
    assert_eq!(res.labels[3], res.labels[4]);
    assert_eq!(res.labels[4], res.labels[5]);
    assert_eq!(res.labels[6], res.labels[7]);
    assert_eq!(res.labels[7], res.labels[8]);
    assert_ne!(res.labels[0], res.labels[3]);
    assert_ne!(res.labels[0], res.labels[6]);
    assert_ne!(res.labels[3], res.labels[6]);
}

#[test]
fn single_cluster_finds_exact_mean() {
    let points = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
    let res = kmeans(&points, 1, 10, 7);
    assert_eq!(res.labels, vec![0, 0, 0]);
    assert!((res.centroids[0][0] - 3.0).abs() < 1e-12);
    assert!((res.centroids[0][1] - 4.0).abs() < 1e-12);
    assert!((res.inertia - 16.0).abs() < 1e-12);
}

#[test]
fn deterministic_with_same_seed_and_init_picks_from_data() {
    let points: Vec<Vec<f64>> = (0..12)
        .map(|i| vec![(i / 4) as f64 * 10.0, (i % 4) as f64 * 0.1])
        .collect();
    let init1 = kmeans_plus_plus_init(&points, 3, 1234);
    let init2 = kmeans_plus_plus_init(&points, 3, 1234);
    assert_eq!(init1, init2);
    for c in &init1 {
        assert!(points.contains(c));
    }
    let r1 = kmeans(&points, 3, 25, 1234);
    let r2 = kmeans(&points, 3, 25, 1234);
    assert_eq!(r1, r2);
}
