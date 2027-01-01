#[test]
fn kd_tree_nearest_and_range_match_brute_force() {
    let pts: Vec<(f64, f64)> = (0..120).map(|i| (((i * 37) % 53) as f64 * 0.25, ((i * 19 + 7) % 41) as f64 * 0.25)).collect();
    let tree = KdTree::build(&pts);
    assert_eq!(tree.len, 120);
    let rect = (2.0, 1.0, 6.0, 5.0);
    let got = tree.range(rect.0, rect.1, rect.2, rect.3);
    let mut expect: Vec<usize> = pts.iter().enumerate()
        .filter(|(_, &(x, y))| x >= rect.0 && x <= rect.2 && y >= rect.1 && y <= rect.3).map(|(i, _)| i).collect();
    expect.sort_unstable();
    assert_eq!(got, expect);
    for &(qx, qy) in &[(0.0, 0.0), (3.3, 2.7), (10.0, 8.0), (5.5, 4.5)] {
        let (id, d) = tree.nearest(qx, qy).unwrap();
        let (bid, bd) = pts.iter().enumerate().map(|(i, &(x, y))| (i, (x - qx).powi(2) + (y - qy).powi(2)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(a.0.cmp(&b.0))).unwrap();
        assert!((d - bd).abs() < 1e-9);
        assert_eq!(d, pts[id].0.sub(qx).powi(2) + pts[id].1.sub(qy).powi(2));
        let _ = bid;
    }
}

#[test]
fn ball_tree_nearest_matches_brute_force() {
    let pts: Vec<(f64, f64)> = (0..60).map(|i| (((i * 13) % 37) as f64 * 0.3, ((i * 7) % 29) as f64 * 0.3)).collect();
    let tree = BallTree::build(&pts);
    for &(qx, qy) in &[(1.0, 1.0), (-2.0, 5.0), (8.0, 2.0)] {
        let (id, d) = tree.nearest(qx, qy).unwrap();
        let bd = pts.iter().enumerate().map(|(i, &(x, y))| (i, (x - qx).powi(2) + (y - qy).powi(2)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap().1;
        assert!((d - bd).abs() < 1e-9);
        assert!(id < pts.len());
    }
}

#[test]
fn empty_and_boundary_queries() {
    let kd = KdTree::build(&[]);
    assert!(kd.nearest(0.0, 0.0).is_none());
    assert!(kd.range(0.0, 0.0, 1.0, 1.0).is_empty());
    let bt = BallTree::build(&[]);
    assert!(bt.nearest(0.0, 0.0).is_none());
    let single = KdTree::build(&[(2.0, 3.0)]);
    assert_eq!(single.nearest(0.0, 0.0).unwrap().0, 0);
    assert_eq!(single.range(2.0, 3.0, 2.0, 3.0), vec![0]);
    assert_eq!(single.range(2.1, 3.0, 3.0, 4.0), Vec::<usize>::new());
}
trait SubExt { fn sub(self, other: f64) -> f64; }
impl SubExt for f64 { fn sub(self, other: f64) -> f64 { self - other } }
