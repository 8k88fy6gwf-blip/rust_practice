#[test]
fn linear_edge_interpolation_hits_exact_fraction() {
    let p = interpolate_edge(
        Point2 { x: 0.0, y: 0.0 },
        -1.0,
        Point2 { x: 4.0, y: 0.0 },
        3.0,
        0.0,
    );
    assert!((p.x - 1.0).abs() < 1e-12);
    assert!((p.y - 0.0).abs() < 1e-12);
}

#[test]
fn marching_squares_circle_contour_lies_on_radius() {
    let n = 15usize;
    let cx = 7.0;
    let cy = 7.0;
    let r = 4.2;
    let mut field = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            field.push(r - (dx * dx + dy * dy).sqrt());
        }
    }
    let segs = marching_squares(&field, n, n, 0.0);
    assert!(segs.len() > 20);
    for s in &segs {
        for p in [s.a, s.b] {
            let dist = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
            assert!((dist - r).abs() < 0.25, "point ({},{}) dist={dist}", p.x, p.y);
        }
    }
}

#[test]
fn marching_squares_uniform_field_emits_no_segments() {
    let field = vec![5.0; 16];
    assert!(marching_squares(&field, 4, 4, 1.0).is_empty());
    assert!(marching_squares(&field, 4, 4, 9.0).is_empty());
}
