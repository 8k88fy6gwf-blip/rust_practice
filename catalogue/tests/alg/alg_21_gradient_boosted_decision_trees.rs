#[test]
fn leaf_weight_and_node_score_with_l1_l2() {
    let s = GradHess::new(4.0, 2.0);
    // No L1: w = -4 / (2 + 2) = -1, score = 16 / 4 = 4
    assert!((leaf_weight(s, 2.0, 0.0) - (-1.0)).abs() < 1e-12);
    assert!((node_score(s, 2.0, 0.0) - 4.0).abs() < 1e-12);

    // L1 soft-thresholding shrinks gradient toward zero
    assert!((leaf_weight(s, 2.0, 1.0) - (-0.75)).abs() < 1e-12);
    assert!((node_score(s, 2.0, 1.0) - 2.25).abs() < 1e-12);

    // Gradient within [-alpha, alpha] is clipped to zero
    assert_eq!(leaf_weight(GradHess::new(0.5, 3.0), 1.0, 1.0), 0.0);
    assert_eq!(node_score(GradHess::new(-0.5, 3.0), 1.0, 1.0), 0.0);
}

#[test]
fn split_gain_respects_min_child_hess_and_gamma() {
    let cfg = SplitConfig {
        lambda: 0.0,
        alpha: 0.0,
        gamma: 1.0,
        min_child_hess: 2.0,
    };
    assert_eq!(split_gain(GradHess::new(-4.0, 1.0), GradHess::new(4.0, 3.0), &cfg), None);

    let g = split_gain(GradHess::new(-4.0, 2.0), GradHess::new(4.0, 2.0), &cfg).unwrap();
    // 0.5 * (16/2 + 16/2 - 0/4) - 1.0 = 7.0
    assert!((g - 7.0).abs() < 1e-12);
}

#[test]
fn histogram_finds_exact_separator() {
    let values = [0.0, 0.1, 0.2, 0.8, 0.9, 1.0];
    let stats = [
        GradHess::new(-2.0, 1.0),
        GradHess::new(-2.0, 1.0),
        GradHess::new(-2.0, 1.0),
        GradHess::new(2.0, 1.0),
        GradHess::new(2.0, 1.0),
        GradHess::new(2.0, 1.0),
    ];
    let (edges, bins) = build_histogram(&values, &stats, 4);
    assert_eq!(edges.len(), 4);
    assert_eq!(bins.len(), 4);

    let cfg = SplitConfig::default();
    let best = find_best_split(&bins, &cfg).expect("expected valid split");
    // Left half has negative grads -> positive leaf weight; right half negative leaf weight
    assert!(best.bin_index == 0 || best.bin_index == 1 || best.bin_index == 2);
    assert!(best.left_weight > 0.0 && best.right_weight < 0.0);
    assert!(best.gain > 5.0);
}

#[test]
fn find_best_split_all_picks_informative_feature() {
    let noisy = vec![
        GradHess::new(0.0, 2.0),
        GradHess::new(0.0, 2.0),
        GradHess::new(0.0, 2.0),
    ];
    let informative = vec![
        GradHess::new(-5.0, 2.0),
        GradHess::new(0.0, 2.0),
        GradHess::new(5.0, 2.0),
    ];
    let (feat, cand) = find_best_split_all(&[noisy, informative], &SplitConfig::default())
        .expect("should pick feature 1");
    assert_eq!(feat, 1);
    assert!(cand.gain > 5.0);
}
