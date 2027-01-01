#[test]
fn tree_splits_separable_and_xor_data() {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for i in 0..60 {
        let v = (i as f64 - 30.0) / 10.0;
        x.push(vec![v, if i % 2 == 0 { 0.5 } else { -0.5 }]);
        y.push(if v > 0.0 { 1 } else { 0 });
    }
    let tree = DecisionTree::fit(&x, &y, 3, 1);
    assert!(tree.depth() <= 3 && tree.depth() >= 1);
    for (p, &label) in x.iter().zip(&y) { assert_eq!(tree.predict(p), label); }
    let grid_x: Vec<Vec<f64>> = (-3..=3).map(|i| vec![i as f64]).collect();
    let grid_y: Vec<usize> = (-3..=3).map(|i| if i < -1 { 0 } else if i <= 1 { 1 } else { 2 }).collect();
    let multi = DecisionTree::fit(&grid_x, &grid_y, 2, 1);
    assert_eq!(multi.depth(), 2);
    for (p, &label) in grid_x.iter().zip(&grid_y) { assert_eq!(multi.predict(p), label); }
}

#[test]
fn forest_is_deterministic_and_accurate() {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for i in 0..100 {
        let a = (i % 10) as f64 - 4.5;
        let b = (i / 10) as f64 - 4.5;
        x.push(vec![a, b]);
        y.push(if a + b > 0.0 { 1 } else { 0 });
    }
    let f1 = RandomForest::fit(&x, &y, 8, 4, 42);
    let f2 = RandomForest::fit(&x, &y, 8, 4, 42);
    assert_eq!(f1.trees.len(), 8);
    assert!(f1.accuracy(&x, &y) > 0.9, "accuracy {}", f1.accuracy(&x, &y));
    for p in &x { assert_eq!(f1.predict(p), f2.predict(p)); }
}

#[test]
fn depth_zero_is_majority_and_features_are_respected() {
    let x = vec![vec![1.0, 100.0], vec![2.0, 0.0], vec![3.0, -5.0]];
    let y = vec![0, 1, 1];
    let stump = DecisionTree::fit(&x, &y, 0, 1);
    assert_eq!(stump.predict(&[0.0, 0.0]), 1);
    assert_eq!(stump.depth(), 0);
    let f0 = DecisionTree::fit_with_features(&x, &y, 2, 1, &[0]);
    assert_eq!(f0.features, vec![0]);
    for (p, &label) in x.iter().zip(&y) { assert_eq!(f0.predict(p), label); }
}
