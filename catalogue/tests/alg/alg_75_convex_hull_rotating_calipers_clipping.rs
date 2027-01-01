fn brute_diameter(pts: &[Point]) -> f64 {
    let mut best = 0.0f64;
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            let d = ((pts[i].x - pts[j].x).powi(2) + (pts[i].y - pts[j].y).powi(2)).sqrt();
            best = best.max(d);
        }
    }
    best
}

#[test]
fn monotone_chain_handles_duplicates_and_collinear_points() {
    let pts = vec![
        Point::new(0.0, 0.0), Point::new(1.0, 0.0), Point::new(2.0, 0.0),
        Point::new(2.0, 0.0), Point::new(1.0, 1.0), Point::new(0.0, 1.0),
        Point::new(1.0, 0.5),
    ];
    let hull = convex_hull(&pts);
    assert_eq!(hull.len(), 4);
    assert!((polygon_area(&hull) - 1.5).abs() < 1e-9);
    let collinear = vec![Point::new(0.0, 0.0), Point::new(1.0, 1.0), Point::new(2.0, 2.0)];
    let h = convex_hull(&collinear);
    assert_eq!(h.len(), 2);
    assert_eq!(convex_hull(&[]).len(), 0);
}

#[test]
fn rotating_calipers_diameter_matches_brute_force_and_width() {
    let raw = [(0.0, 0.0), (4.0, 0.5), (5.0, 3.0), (2.0, 5.0), (-1.0, 3.0), (2.0, 2.0)];
    let pts: Vec<Point> = raw.iter().map(|&(x, y)| Point::new(x, y)).collect();
    let hull = convex_hull(&pts);
    let d = polygon_diameter(&hull);
    let brute = brute_diameter(&hull);
    assert!((d - brute).abs() < 1e-9, "calipers {d} brute {brute}");
    let w = polygon_width(&hull);
    assert!(w > 0.0 && w <= d);
    let square = vec![Point::new(0.0, 0.0), Point::new(4.0, 0.0), Point::new(4.0, 4.0), Point::new(0.0, 4.0)];
    assert!((polygon_diameter(&square) - (32.0f64).sqrt()).abs() < 1e-9);
    assert!((polygon_width(&square) - 4.0).abs() < 1e-9);
}

#[test]
fn clipping_and_point_in_polygon() {
    let clip = vec![
        Point::new(0.0, 0.0), Point::new(10.0, 0.0),
        Point::new(10.0, 10.0), Point::new(0.0, 10.0),
    ];
    let subject = vec![
        Point::new(-5.0, -5.0), Point::new(5.0, -5.0),
        Point::new(5.0, 5.0), Point::new(-5.0, -5.0),
    ];
    let clipped = clip_polygon_sutherland_hodgman(&subject, &clip);
    assert!((polygon_area(&clipped) - 12.5).abs() < 1e-8, "area {}", polygon_area(&clipped));
    assert!(clipped.iter().all(|p| p.x >= -1e-9 && p.y >= -1e-9));
    assert!(point_in_polygon(&clip, Point::new(5.0, 5.0)));
    assert!(!point_in_polygon(&clip, Point::new(11.0, 5.0)));
    assert!(!point_in_polygon(&clip, Point::new(-0.1, 2.0)));
}
