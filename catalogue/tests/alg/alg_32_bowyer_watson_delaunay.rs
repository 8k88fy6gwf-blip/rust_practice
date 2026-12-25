#[test]
fn orient2d_ccw_cw_collinear_and_large_coords() {
    let a = IPoint::new(0, 0);
    let b = IPoint::new(10, 0);
    let c = IPoint::new(0, 10);
    assert!(orient2d(a, b, c) > 0);
    assert!(orient2d(a, c, b) < 0);
    assert_eq!(orient2d(a, IPoint::new(5, 5), IPoint::new(10, 10)), 0);

    // Exact near-collinear test that would lose precision in f64
    let p1 = IPoint::new(0, 0);
    let p2 = IPoint::new(1_000_000_000, 1_000_000_000);
    let p3 = IPoint::new(2_000_000_000, 2_000_000_001);
    assert_eq!(orient2d(p1, p2, p3), 1_000_000_000);
}

#[test]
fn incircle_inside_outside_and_cocircular() {
    let a = IPoint::new(0, 0);
    let b = IPoint::new(4, 0);
    let c = IPoint::new(4, 4);
    let d_on = IPoint::new(0, 4);
    let d_in = IPoint::new(2, 2);
    let d_out = IPoint::new(5, 5);

    assert_eq!(incircle(a, b, c, d_on), 0);
    assert!(incircle(a, b, c, d_in) > 0);
    assert!(incircle(a, b, c, d_out) < 0);
    // Winding-independent
    assert!(incircle(a, c, b, d_in) > 0);
}

#[test]
fn circumcircle_matches_known_square_and_rejects_collinear() {
    let ((cx, cy), r2) = circumcircle(IPoint::new(0, 0), IPoint::new(2, 0), IPoint::new(0, 2)).unwrap();
    assert!((cx - 1.0).abs() < 1e-12);
    assert!((cy - 1.0).abs() < 1e-12);
    assert!((r2 - 2.0).abs() < 1e-12);
    assert_eq!(circumcircle(IPoint::new(0, 0), IPoint::new(1, 1), IPoint::new(2, 2)), None);
}
