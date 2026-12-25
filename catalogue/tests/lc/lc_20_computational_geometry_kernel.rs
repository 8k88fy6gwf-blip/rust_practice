#[test]
fn convex_hull_square_with_interior_and_collinear() {
    let pts = [
        Point { x: 0, y: 0 },
        Point { x: 2, y: 0 },
        Point { x: 4, y: 0 },
        Point { x: 4, y: 4 },
        Point { x: 2, y: 4 },
        Point { x: 0, y: 4 },
        Point { x: 2, y: 2 },
        Point { x: 0, y: 0 },
    ];
    let hull = convex_hull(&pts);
    assert_eq!(
        hull,
        vec![
            Point { x: 0, y: 0 },
            Point { x: 4, y: 0 },
            Point { x: 4, y: 4 },
            Point { x: 0, y: 4 },
        ]
    );
    assert_eq!(polygon_area_twice(&hull), 32);
    assert_eq!(diameter_squared(&pts), 32);
}

#[test]
fn rotating_calipers_matches_brute_force() {
    let pts = [
        Point { x: -3, y: 1 },
        Point { x: -1, y: 5 },
        Point { x: 4, y: 6 },
        Point { x: 7, y: 2 },
        Point { x: 6, y: -4 },
        Point { x: 0, y: -5 },
        Point { x: -4, y: -2 },
        Point { x: 1, y: 1 },
        Point { x: 2, y: 2 },
    ];
    let mut brute = 0i128;
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            brute = brute.max(dist2(pts[i], pts[j]));
        }
    }
    assert_eq!(diameter_squared(&pts), brute);
}

#[test]
fn geometry_large_coordinates_no_overflow() {
    let big = 1_000_000_000_000i64;
    let pts = [
        Point { x: 0, y: 0 },
        Point { x: big, y: 0 },
        Point { x: 0, y: big },
    ];
    assert_eq!(cross(pts[0], pts[1], pts[2]), (big as i128) * (big as i128));
    assert_eq!(diameter_squared(&pts), 2 * (big as i128) * (big as i128));
    assert_eq!(polygon_area_twice(&convex_hull(&pts)), (big as i128) * (big as i128));
}

#[test]
fn geometry_degenerate_inputs() {
    assert!(convex_hull(&[]).is_empty());
    assert_eq!(diameter_squared(&[Point { x: 5, y: 5 }]), 0);
    let col = [
        Point { x: 0, y: 0 },
        Point { x: 1, y: 1 },
        Point { x: 3, y: 3 },
    ];
    assert_eq!(convex_hull(&col), vec![Point { x: 0, y: 0 }, Point { x: 3, y: 3 }]);
    assert_eq!(diameter_squared(&col), 18);
}
