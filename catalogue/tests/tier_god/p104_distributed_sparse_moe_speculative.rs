#[test]
fn softmax_is_shift_invariant_and_sums_to_one() {
    let a = softmax(&[1.0, 2.0, 3.0]);
    let b = softmax(&[1001.0, 1002.0, 1003.0]);
    assert!((a.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    for (x, y) in a.iter().zip(b.iter()) {
        assert!((x - y).abs() < 1e-6);
    }
}

#[test]
fn route_token_selects_top_k_and_renormalizes() {
    let d = route_token(&[0.5, 3.0, 1.0, 3.0], 2);
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].expert, 1);
    assert_eq!(d[1].expert, 3);
    assert!((d[0].weight - 0.5).abs() < 1e-6);
    assert!((d[1].weight - 0.5).abs() < 1e-6);
}

#[test]
fn batch_route_tracks_loads_and_balanced_aux_loss() {
    let batch = vec![
        vec![10.0, 0.0],
        vec![0.0, 10.0],
    ];
    let (decisions, stats) = batch_route(&batch, 2, 1);
    assert_eq!(decisions[0][0].expert, 0);
    assert_eq!(decisions[1][0].expert, 1);
    assert_eq!(stats.loads, vec![1, 1]);
    assert!((stats.aux_loss - 1.0).abs() < 1e-3);
}

#[test]
fn verify_speculative_handles_partial_and_full_match() {
    let (out, n) = verify_speculative(&[10, 20, 99, 40], &[10, 20, 30, 40]);
    assert_eq!(n, 2);
    assert_eq!(out, vec![10, 20, 30]);

    let (full, m) = verify_speculative(&[1, 2], &[1, 2, 3]);
    assert_eq!(m, 2);
    assert_eq!(full, vec![1, 2, 3]);
}
