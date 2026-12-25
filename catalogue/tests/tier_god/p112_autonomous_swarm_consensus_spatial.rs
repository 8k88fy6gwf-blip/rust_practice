#[test]
fn trilateration_recovers_exact_position() {
    let target = Point2D { x: 3.2, y: 4.7 };
    let beacons = [
        Point2D { x: 0.0, y: 0.0 },
        Point2D { x: 10.0, y: 0.0 },
        Point2D { x: 0.0, y: 10.0 },
        Point2D { x: 10.0, y: 10.0 },
    ];
    let anchors: Vec<RangeAnchor> = beacons
        .iter()
        .map(|&pos| RangeAnchor { pos, dist: distance(pos, target) })
        .collect();
    let est = trilaterate_2d(&anchors).unwrap();
    assert!((est.x - target.x).abs() < 1e-6);
    assert!((est.y - target.y).abs() < 1e-6);
}

#[test]
fn collinear_anchors_return_none() {
    let anchors = [
        RangeAnchor { pos: Point2D { x: 0.0, y: 0.0 }, dist: 1.0 },
        RangeAnchor { pos: Point2D { x: 2.0, y: 0.0 }, dist: 1.0 },
        RangeAnchor { pos: Point2D { x: 4.0, y: 0.0 }, dist: 3.0 },
    ];
    assert_eq!(trilaterate_2d(&anchors), None);
}

#[test]
fn trimmed_mean_rejects_byzantine_outliers() {
    let estimates = [
        Point2D { x: -999.0, y: 500.0 },
        Point2D { x: 1.0, y: 2.0 },
        Point2D { x: 2.0, y: 3.0 },
        Point2D { x: 3.0, y: 4.0 },
        Point2D { x: 1000.0, y: -800.0 },
    ];
    let c = trimmed_mean_consensus(&estimates, 1).unwrap();
    assert!((c.x - 2.0).abs() < 1e-9);
    assert!((c.y - 3.0).abs() < 1e-9);
}
