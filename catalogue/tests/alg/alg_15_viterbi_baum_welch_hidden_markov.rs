fn health_hmm() -> Hmm {
    // States: 0 = Healthy, 1 = Fever
    // Obs: 0 = normal, 1 = cold, 2 = dizzy
    Hmm {
        start_log: vec![0.6f64.ln(), 0.4f64.ln()],
        trans_log: vec![
            vec![0.7f64.ln(), 0.3f64.ln()],
            vec![0.4f64.ln(), 0.6f64.ln()],
        ],
        emit_log: vec![
            vec![0.5f64.ln(), 0.4f64.ln(), 0.1f64.ln()],
            vec![0.1f64.ln(), 0.3f64.ln(), 0.6f64.ln()],
        ],
    }
}

#[test]
fn log_sum_exp_handles_extreme_magnitudes() {
    let vals = [-1000.0, -1001.0, -1002.0];
    let expected = -1000.0 + (1.0 + (-1.0f64).exp() + (-2.0f64).exp()).ln();
    assert!((log_sum_exp(&vals) - expected).abs() < 1e-12);
    assert_eq!(log_sum_exp(&[f64::NEG_INFINITY, f64::NEG_INFINITY]), f64::NEG_INFINITY);
}

#[test]
fn classic_healthy_fever_viterbi_vector() {
    let hmm = health_hmm();
    let (path, log_p) = hmm.viterbi(&[0, 1, 2]);
    assert_eq!(path, vec![0, 0, 1]);
    // Exact probability = 0.6*0.5 * 0.7*0.4 * 0.3*0.6 = 0.01512
    assert!((log_p.exp() - 0.01512).abs() < 1e-12);
}

#[test]
fn forward_likelihood_bounds_viterbi_and_avoids_underflow() {
    let hmm = health_hmm();
    let obs: Vec<usize> = (0..1000).map(|i| i % 3).collect();
    let (path, vit_log) = hmm.viterbi(&obs);
    let fwd_log = hmm.forward_log_prob(&obs);

    assert_eq!(path.len(), 1000);
    assert!(vit_log.is_finite() && fwd_log.is_finite());
    assert!(fwd_log >= vit_log - 1e-10);
}
