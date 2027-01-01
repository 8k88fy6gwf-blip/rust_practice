fn brute(items: &[u32], txs: &[Vec<u32>], min: f64) -> Vec<(Vec<u32>, usize)> {
    let threshold = ((min * txs.len() as f64).ceil() as usize).max(1);
    let n = items.len();
    let mut out = Vec::new();
    for mask in 1u32..(1 << n) {
        let set: Vec<u32> = (0..n).filter(|i| mask & (1 << i) != 0).map(|i| items[i]).collect();
        let c = txs.iter().filter(|tx| set.iter().all(|i| tx.contains(i))).count();
        if c >= threshold { out.push((set, c)); }
    }
    out.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
    out
}

#[test]
fn apriori_and_fp_growth_match_brute_force() {
    let txs = vec![
        vec![1, 2, 3], vec![1, 2], vec![1, 3], vec![2, 3, 4],
        vec![1, 2, 3], vec![2, 4], vec![1, 2, 4],
    ];
    let expected = brute(&[1, 2, 3, 4], &txs, 0.4);
    let ap = apriori(&txs, 0.4);
    let fp = fp_growth(&txs, 0.4);
    assert_eq!(ap, expected);
    assert_eq!(fp, expected);
    assert_eq!(apriori(&[], 0.5), Vec::new());
    assert_eq!(fp_growth(&txs, 1.1), Vec::new());
}

#[test]
fn supports_counts_are_sensible() {
    let txs = vec![vec![1, 2, 3], vec![1, 2], vec![1, 3], vec![2, 3, 4], vec![1, 2, 3], vec![2, 4], vec![1, 2, 4]];
    let fp = fp_growth(&txs, 0.25);
    let three = fp.iter().find(|(s, _)| s == &vec![1, 2, 3]).unwrap();
    assert_eq!(three.1, 2);
    let two = fp.iter().find(|(s, _)| s == &vec![1, 3]).unwrap();
    assert_eq!(two.1, 3);
}

#[test]
fn association_rule_confidence_and_lift() {
    let txs = vec![vec![1, 2], vec![1, 2], vec![1, 3], vec![2, 4]];
    let (conf, lift) = rule_confidence_lift(&[1], &[2], &txs).unwrap();
    assert!((conf - 2.0 / 3.0).abs() < 1e-12, "conf {conf}");
    // P(2)=3/4, lift = (2/3)/(3/4) = 8/9
    assert!((lift - 8.0 / 9.0).abs() < 1e-12, "lift {lift}");
    assert!(rule_confidence_lift(&[9], &[2], &txs).is_none());
}
