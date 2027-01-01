use super::*;

fn tree4() -> Clade {
    Clade::Internal(
        Box::new(Clade::Internal(Box::new(Clade::Leaf(0)), Box::new(Clade::Leaf(1)))),
        Box::new(Clade::Internal(Box::new(Clade::Leaf(2)), Box::new(Clade::Leaf(3)))),
    )
}

#[test]
fn fitch_scores_known_patterns() {
    let t = tree4();
    assert_eq!(fitch_score(&t, &[0, 0, 1, 1]), 1);
    assert_eq!(fitch_score(&t, &[0, 1, 1, 1]), 1);
    assert_eq!(fitch_score(&t, &[0, 0, 0, 0]), 0);
    assert_eq!(fitch_score(&t, &[0, 1, 0, 1]), 2);
    assert_eq!(fitch_root_set(&t, &[0, 0, 1, 1]), [0u8, 1u8].into_iter().collect());
    let splits = fitch_split_sets(&t);
    assert_eq!(splits.len(), 3);
}

#[test]
fn alignment_score_and_constant_sites() {
    let t = tree4();
    let alignment = vec![
        vec![0, 0, 1, 1],
        vec![0, 1, 1, 1],
        vec![0, 0, 0, 0],
        vec![1, 1, 1, 1],
    ];
    assert_eq!(parsimony_score(&t, &alignment), 5);
    let zeros = vec![vec![5u8; 10]; 4];
    assert_eq!(parsimony_score(&t, &zeros), 0);
    assert_eq!(parsimony_score(&t, &[]), 0);
}

#[test]
fn bootstrap_is_deterministic_and_bounded() {
    let t = tree4();
    let alignment = vec![
        vec![0, 0, 1, 1, 0, 1, 1, 0],
        vec![0, 1, 1, 1, 0, 0, 1, 1],
        vec![1, 0, 1, 0, 1, 1, 0, 0],
        vec![0, 1, 1, 1, 0, 1, 1, 1],
    ];
    let a = bootstrap_parsimony_scores(&t, &alignment, 100, 42);
    let b = bootstrap_parsimony_scores(&t, &alignment, 100, 42);
    assert_eq!(a, b);
    assert_eq!(a.len(), 100);
    let full = parsimony_score(&t, &alignment);
    let mean = a.iter().sum::<usize>() as f64 / a.len() as f64;
    assert!(mean > 0.0 && mean < (full * 3) as f64 + 1.0);
    let all_zero = bootstrap_parsimony_scores(&t, &vec![vec![0u8; 5]; 4], 10, 1);
    assert!(all_zero.iter().all(|&s| s == 0));
}
