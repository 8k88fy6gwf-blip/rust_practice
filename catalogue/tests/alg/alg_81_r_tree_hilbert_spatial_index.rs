#[test]
fn hilbert_roundtrip_and_locality() {
    let n = 8u32;
    let mut seen = std::collections::HashSet::new();
    for x in 0..n {
        for y in 0..n {
            let d = xy2d(n, x, y);
            assert!(d < (n * n) as u64);
            assert!(seen.insert(d));
            assert_eq!(d2xy(n, d), (x, y));
        }
    }
    // Consecutive Hilbert indices are adjacent grid cells.
    for d in 0..(n * n - 1) as u64 {
        let (x1, y1) = d2xy(n, d);
        let (x2, y2) = d2xy(n, d + 1);
        let manhattan = x1.abs_diff(x2) + y1.abs_diff(y2);
        assert_eq!(manhattan, 1, "d={d} ({x1},{y1}) -> ({x2},{y2})");
    }
}

#[test]
fn rtree_queries_and_nearest_match_brute_force() {
    let mut tree = RTree::new(4);
    let mut points = Vec::new();
    for i in 0..60usize {
        let x = ((i * 37) % 53) as f64 * 0.25;
        let y = ((i * 17 + 5) % 41) as f64 * 0.25;
        let r = Rect::point(x, y);
        points.push(r);
        tree.insert(r, i);
    }
    assert_eq!(tree.len(), 60);
    let query = Rect::new(2.0, 1.0, 6.0, 4.0);
    let got = tree.query(&query);
    let mut expected: Vec<usize> = points.iter().enumerate()
        .filter(|(_, r)| r.intersects(&query)).map(|(i, _)| i).collect();
    expected.sort_unstable();
    assert_eq!(got, expected);
    for (qx, qy) in [(0.0, 0.0), (3.3, 2.7), (10.0, 8.0), (5.5, 4.5)] {
        let (id, d2) = tree.nearest(qx, qy).unwrap();
        let brute = points.iter().enumerate()
            .map(|(i, r)| (i, r.distance_sq_to_point(qx, qy)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(a.0.cmp(&b.0))).unwrap();
        assert!((d2 - brute.1).abs() < 1e-9, "point ({qx},{qy}) got id {id} d2 {d2} brute {:?}", brute);
        let best_d2 = brute.1;
        assert!(points[id].distance_sq_to_point(qx, qy) <= best_d2 + 1e-9);
    }
}

#[test]
fn empty_and_rectangle_queries() {
    let mut tree = RTree::new(4);
    assert!(tree.query(&Rect::point(0.0, 0.0)).is_empty());
    assert!(tree.nearest(0.0, 0.0).is_none());
    tree.insert(Rect::new(0.0, 0.0, 2.0, 2.0), 10);
    tree.insert(Rect::new(1.0, 1.0, 3.0, 3.0), 20);
    tree.insert(Rect::new(10.0, 10.0, 11.0, 11.0), 30);
    assert_eq!(tree.query(&Rect::new(0.5, 0.5, 1.5, 1.5)), vec![10, 20]);
    assert_eq!(tree.nearest(10.5, 10.5).unwrap().0, 30);
}
