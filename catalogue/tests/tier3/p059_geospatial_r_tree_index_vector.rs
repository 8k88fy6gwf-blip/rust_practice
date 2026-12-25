#[test]
fn bbox_geometry_helpers() {
    let a = BBox { min_x: 0.0, min_y: 0.0, max_x: 2.0, max_y: 2.0 };
    let b = BBox { min_x: 1.0, min_y: 1.0, max_x: 3.0, max_y: 3.0 };
    let c = BBox { min_x: 5.0, min_y: 5.0, max_x: 6.0, max_y: 6.0 };
    assert!(a.intersects(&b));
    assert!(!a.intersects(&c));
    assert_eq!(a.area(), 4.0);
    assert_eq!(a.union(&b), BBox { min_x: 0.0, min_y: 0.0, max_x: 3.0, max_y: 3.0 });
    assert_eq!(a.enlargement(&b), 5.0);
}

#[test]
fn rtree_splits_and_answers_range_queries() {
    let mut tree = RTree::new();
    assert!(tree.is_empty());
    for i in 0..30 {
        let x = (i * 10) as f64;
        tree.insert(
            BBox { min_x: x, min_y: x, max_x: x + 4.0, max_y: x + 4.0 },
            i,
        );
    }
    assert_eq!(tree.len(), 30);
    let hits = tree.query(&BBox { min_x: 18.0, min_y: 18.0, max_x: 52.0, max_y: 52.0 });
    let mut ids: Vec<i32> = hits.into_iter().copied().collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![2, 3, 4, 5]);
}

#[test]
fn rtree_empty_query_misses() {
    let mut tree = RTree::new();
    tree.insert(BBox { min_x: 0.0, min_y: 0.0, max_x: 1.0, max_y: 1.0 }, "origin");
    let hits = tree.query(&BBox { min_x: 10.0, min_y: 10.0, max_x: 12.0, max_y: 12.0 });
    assert!(hits.is_empty());
}
