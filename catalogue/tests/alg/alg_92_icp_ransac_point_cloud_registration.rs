#[test]
fn rigid_estimation_recovers_known_transform() {
    let src: Vec<Point2> = (0..5).flat_map(|y| (0..5).map(move |x| Point2::new(x as f64, y as f64))).collect();
    let theta = 0.25f64;
    let t = Rigid2D { cos: theta.cos(), sin: theta.sin(), tx: 1.5, ty: -0.75 };
    let dst: Vec<Point2> = src.iter().map(|p| t.apply(*p)).collect();
    let est = estimate_rigid_2d(&src, &dst).unwrap();
    assert!((est.cos - t.cos).abs() < 1e-9 && (est.sin - t.sin).abs() < 1e-9);
    assert!((est.tx - t.tx).abs() < 1e-9 && (est.ty - t.ty).abs() < 1e-9);
    assert!(estimate_rigid_2d(&src, &dst[..3]).is_none());
    assert!(estimate_rigid_2d(&[], &[]).is_none());
}

#[test]
fn icp_aligns_translated_cloud_and_reports_error() {
    let src: Vec<Point2> = (0..6).flat_map(|y| (0..6).map(move |x| Point2::new(x as f64, y as f64))).collect();
    let t = Rigid2D { cos: 0.15f64.cos(), sin: 0.15f64.sin(), tx: 0.3, ty: -0.25 };
    let dst: Vec<Point2> = src.iter().map(|p| t.apply(*p)).collect();
    let (est, err) = icp_2d(&src, &dst, 60, 1e-10).unwrap();
    assert!(err < 1e-12, "residual {err}");
    assert!((est.cos - t.cos).abs() < 1e-9 && (est.sin - t.sin).abs() < 1e-9);
    assert!((est.tx - t.tx).abs() < 1e-9 && (est.ty - t.ty).abs() < 1e-9);
    for p in &src {
        let a = est.apply(*p);
        let b = t.apply(*p);
        assert!((a.x - b.x).abs() < 1e-8 && (a.y - b.y).abs() < 1e-8);
    }
}

#[test]
fn ransac_line_ignores_outliers_deterministically() {
    let mut pts: Vec<Point2> = (0..30).map(|i| {
        let x = i as f64 * 0.3;
        Point2::new(x, 2.0 * x + 1.0)
    }).collect();
    pts.push(Point2::new(0.5, 10.0));
    pts.push(Point2::new(2.0, -8.0));
    pts.push(Point2::new(6.0, 20.0));
    let (m, b) = ransac_line(&pts, 200, 0.05, 42).unwrap();
    assert!((m - 2.0).abs() < 0.05, "m {m}");
    assert!((b - 1.0).abs() < 0.1, "b {b}");
    let (m2, b2) = ransac_line(&pts, 200, 0.05, 42).unwrap();
    assert_eq!((m, b), (m2, b2));
    assert!(ransac_line(&[Point2::new(0.0, 0.0)], 10, 0.1, 1).is_none());
}
