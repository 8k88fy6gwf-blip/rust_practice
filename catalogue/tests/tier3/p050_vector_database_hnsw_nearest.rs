#[test]
fn cosine_and_l2_metrics() {
    assert!((cosine_similarity(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-6);
    assert!((cosine_similarity(&[1.0, 0.0], &[0.0, 1.0])).abs() < 1e-6);
    assert_eq!(cosine_similarity(&[0.0, 0.0], &[1.0, 2.0]), 0.0);
    assert!((l2_distance_sq(&[1.0, 2.0], &[4.0, 6.0]) - 25.0).abs() < 1e-6);
}

#[test]
fn greedy_search_converges_to_best_neighbor() {
    let layer = HnswLayer {
        vectors: vec![
            vec![1.0, 0.0],
            vec![0.8, 0.6],
            vec![0.2, 0.98],
            vec![0.0, 1.0],
        ],
        neighbors: vec![vec![1], vec![0, 2], vec![1, 3], vec![2]],
    };
    let (best, sim) = greedy_search_layer(&layer, &[0.0, 1.0], 0);
    assert_eq!(best, 3);
    assert!((sim - 1.0).abs() < 1e-5);
}

#[test]
fn search_top_k_returns_sorted_nearest_nodes() {
    let layer = HnswLayer {
        vectors: vec![
            vec![1.0, 0.0],
            vec![0.9, 0.436],
            vec![0.6, 0.8],
            vec![0.0, 1.0],
        ],
        neighbors: vec![vec![1], vec![0, 2], vec![1, 3], vec![2]],
    };
    let top2 = search_top_k(&layer, &[0.0, 1.0], 0, 4, 2);
    assert_eq!(top2.len(), 2);
    assert_eq!(top2[0].0, 3);
    assert_eq!(top2[1].0, 2);
    assert!(top2[0].1 >= top2[1].1);
}
