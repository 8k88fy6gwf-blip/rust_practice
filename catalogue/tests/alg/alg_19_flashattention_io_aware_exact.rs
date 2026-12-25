fn pseudo_matrix(rows: usize, cols: usize, seed: u64, scale: f64) -> Vec<f64> {
    let mut x = seed;
    (0..rows * cols)
        .map(|_| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (((x >> 33) as f64) / (u32::MAX as f64 / 2.0) - 0.5) * scale
        })
        .collect()
}

#[test]
fn non_causal_equivalence_with_uneven_tiles() {
    let (n, d) = (13, 8);
    let q = pseudo_matrix(n, d, 1, 2.0);
    let k = pseudo_matrix(n, d, 2, 2.0);
    let v = pseudo_matrix(n, d, 3, 2.0);

    let expected = naive_attention(&q, &k, &v, n, d, false);
    for (bq, bkv) in [(1, 1), (4, 3), (3, 5), (16, 16)] {
        let got = flash_attention_tiled(&q, &k, &v, n, d, bq, bkv, false);
        for (a, b) in expected.iter().zip(got.iter()) {
            assert!((a - b).abs() < 1e-11, "diff {} for tile ({bq},{bkv})", (a - b).abs());
        }
    }
}

#[test]
fn causal_mask_equivalence() {
    let (n, d) = (11, 6);
    let q = pseudo_matrix(n, d, 10, 3.0);
    let k = pseudo_matrix(n, d, 20, 3.0);
    let v = pseudo_matrix(n, d, 30, 3.0);

    let expected = naive_attention(&q, &k, &v, n, d, true);
    let got = flash_attention_tiled(&q, &k, &v, n, d, 4, 3, true);
    for (a, b) in expected.iter().zip(got.iter()) {
        assert!((a - b).abs() < 1e-11);
    }
}

#[test]
fn extreme_logits_stay_numerically_stable() {
    let (n, d) = (6, 4);
    let q = pseudo_matrix(n, d, 7, 100.0);
    let k = pseudo_matrix(n, d, 8, 100.0);
    let v = pseudo_matrix(n, d, 9, 1.0);

    let expected = naive_attention(&q, &k, &v, n, d, false);
    let got = flash_attention_tiled(&q, &k, &v, n, d, 2, 2, false);
    for (&a, &b) in expected.iter().zip(got.iter()) {
        assert!(a.is_finite() && b.is_finite());
        assert!((a - b).abs() < 1e-10);
    }
}
