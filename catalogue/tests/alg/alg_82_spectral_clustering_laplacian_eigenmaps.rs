#[test]
fn normalized_laplacian_properties() {
    let w = vec![
        vec![0.0, 1.0, 0.5, 0.0],
        vec![1.0, 0.0, 0.2, 0.0],
        vec![0.5, 0.2, 0.0, 0.1],
        vec![0.0, 0.0, 0.1, 0.0],
    ];
    let l = normalized_laplacian(&w);
    for i in 0..4 {
        assert!((l[i][i] - 1.0).abs() < 1e-12);
        for j in 0..4 { assert!((l[i][j] - l[j][i]).abs() < 1e-12); }
    }
    // Constant vector times sqrt(degree) is a null vector of L_sym.
    let deg: Vec<f64> = w.iter().map(|r| r.iter().sum()).collect();
    for i in 0..4 {
        let s: f64 = (0..4).map(|j| l[i][j] * deg[j].sqrt()).sum();
        assert!(s.abs() < 1e-10, "row {i} null product {s}");
    }
    let emb = spectral_embedding(&w, 2);
    assert_eq!(emb.len(), 4);
    assert!(emb.iter().all(|r| r.len() == 2));
}

#[test]
fn spectral_clustering_separates_two_blobs() {
    let mut pts = Vec::new();
    for i in 0..6 {
        pts.push(vec![i as f64 * 0.05, (i as f64 * 0.3).sin() * 0.05]);
        pts.push(vec![5.0 + i as f64 * 0.05, 5.0 + (i as f64 * 0.2).cos() * 0.05]);
    }
    let labels = spectral_clustering(&pts, 2, 1.0, 3);
    assert_eq!(labels.len(), 12);
    // Points were pushed interleaved: even indices are blob A, odd are blob B.
    let first = labels[0];
    for i in (0..12).step_by(2) { assert_eq!(labels[i], first, "cluster A split at {i}"); }
    for i in (1..12).step_by(2) { assert_eq!(labels[i], labels[1]); assert_ne!(labels[i], first); }
}

#[test]
fn kmeans_and_knn_affinity_are_deterministic_and_valid() {
    let data = vec![vec![0.0], vec![0.1], vec![10.0], vec![10.2]];
    let a = kmeans(&data, 2, 1, 50);
    let b = kmeans(&data, 2, 1, 50);
    assert_eq!(a, b);
    assert_eq!(a[0], a[1]);
    assert_eq!(a[2], a[3]);
    assert_ne!(a[0], a[2]);
    let w = knn_affinity(&data, 1);
    assert_eq!(w[0][1], 1.0);
    assert_eq!(w[1][0], 1.0);
    assert_eq!(w[0][2], 0.0);
    let rbf = rbf_affinity(&data, 0.5);
    assert!(rbf[0][1] > rbf[0][2]);
    assert_eq!(rbf[0][0], 0.0);
}
