fn market() -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let p = vec![vec![0,1,2], vec![0,2,1], vec![1,2,0]];
    let r = vec![vec![2,0,1], vec![1,2,0], vec![0,1,2]];
    (p, r)
}

#[test]
fn produces_perfect_stable_matching() {
    let (p, r) = market();
    let m = gale_shapley(&p, &r);
    assert!(is_stable(&p, &r, &m));
    let mut receiver_seen = std::collections::HashSet::new();
    for &x in &m { assert!(x < 3 && receiver_seen.insert(x)); }
    assert_eq!(m, vec![0, 2, 1]);
}

#[test]
fn proposer_and_receiver_optimal_bounds() {
    let (p, r) = market();
    let po = gale_shapley(&p, &r);
    let ro = receiver_optimal(&p, &r);
    assert!(is_stable(&p, &r, &po));
    assert!(is_stable(&p, &r, &ro));
    // Every proposer weakly prefers the proposer-optimal outcome.
    for i in 0..3 {
        let pos = |prefs: &Vec<usize>, x: usize| prefs.iter().position(|&y| y == x).unwrap();
        assert!(pos(&p[i], po[i]) <= pos(&p[i], ro[i]));
    }
}

#[test]
fn rejects_blocking_pairs_and_bad_matchings() {
    let (p, r) = market();
    assert!(!is_stable(&p, &r, &[0, 1, 2]));
    assert!(!is_stable(&p, &r, &[0, 0, 1]));
    assert!(!is_stable(&p, &r, &[0, 2]));
}
