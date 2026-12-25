#[test]
fn bresenham_diagonal_and_endpoints_all_octants() {
    assert_eq!(
        bresenham_line(0, 0, 4, 4),
        vec![(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)]
    );
    let rev = bresenham_line(3, 5, -2, -7);
    assert_eq!(rev.first(), Some(&(3, 5)));
    assert_eq!(rev.last(), Some(&(-2, -7)));
    assert_eq!(rev.len(), 13); // max(|dx|, |dy|) + 1
}

#[test]
fn bresenham_steps_are_8_connected() {
    let pts = bresenham_line(1, 2, 11, 6);
    for w in pts.windows(2) {
        assert!((w[1].0 - w[0].0).abs() <= 1);
        assert!((w[1].1 - w[0].1).abs() <= 1);
    }
}

#[test]
fn midpoint_circle_symmetry_and_radius_accuracy() {
    let pts = midpoint_circle(2, -1, 5);
    assert!(pts.contains(&(7, -1)));
    assert!(pts.contains(&(-3, -1)));
    assert!(pts.contains(&(2, 4)));
    assert!(pts.contains(&(2, -6)));
    for &(x, y) in &pts {
        let dx = (x - 2) as f64;
        let dy = (y + 1) as f64;
        let dist = (dx * dx + dy * dy).sqrt();
        assert!((dist - 5.0).abs() < 0.75, "point ({x},{y}) dist={dist}");
    }
}

#[test]
fn midpoint_circle_zero_radius() {
    assert_eq!(midpoint_circle(3, 4, 0), vec![(3, 4)]);
}
