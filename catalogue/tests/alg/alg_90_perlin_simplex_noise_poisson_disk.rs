#[test]
fn perlin_and_simplex_ranges_determinism_and_continuity() {
    let n1 = Noise2D::new(42);
    let n2 = Noise2D::new(42);
    let n3 = Noise2D::new(43);
    assert!((n1.perlin(0.0, 0.0)).abs() < 1e-12);
    assert!((n1.perlin(3.0, -2.0)).abs() < 1e-12);
    let mut differs = false;
    for i in 0..50 {
        let x = i as f64 * 0.37;
        let y = i as f64 * 0.19;
        let p = n1.perlin(x, y);
        assert_eq!(p, n2.perlin(x, y));
        assert!(p >= -1.2 && p <= 1.2, "perlin out of range {p}");
        assert!(n1.simplex(x, y) >= -1.5 && n1.simplex(x, y) <= 1.5);
        assert_eq!(n1.simplex(x, y), n2.simplex(x, y));
        let dx = (n1.perlin(x + 1e-3, y) - p).abs();
        assert!(dx < 0.05, "perlin discontinuity {dx}");
        let ds = (n1.simplex(x + 1e-3, y) - n1.simplex(x, y)).abs();
        assert!(ds < 0.2, "simplex discontinuity {ds}");
        if (p - n3.perlin(x, y)).abs() > 1e-9 { differs = true; }
    }
    assert!(differs, "seed should change permutation");
    let f = n1.fbm(1.2, 3.4, 4, 2.0, 0.5);
    assert!(f.is_finite() && f.abs() <= 1.2);
}

#[test]
fn poisson_disk_respects_radius_bounds_and_determinism() {
    let pts = poisson_disk(10.0, 8.0, 1.0, 7);
    let pts2 = poisson_disk(10.0, 8.0, 1.0, 7);
    assert_eq!(pts, pts2);
    assert!(pts.len() > 15, "too few points {}", pts.len());
    for &(x, y) in &pts {
        assert!(x >= 0.0 && x < 10.0 && y >= 0.0 && y < 8.0, "out of bounds ({x},{y})");
    }
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            let dx = pts[i].0 - pts[j].0;
            let dy = pts[i].1 - pts[j].1;
            let d = (dx * dx + dy * dy).sqrt();
            assert!(d >= 1.0 - 1e-9, "points {i},{j} too close: {d}");
        }
    }
    let other = poisson_disk(10.0, 8.0, 1.0, 8);
    assert_ne!(pts, other);
}

#[test]
fn noise_helpers_and_small_sampling_boxes() {
    assert!(poisson_disk(3.0, 3.0, 2.5, 1).len() >= 1);
    let noise = Noise2D::new(1);
    assert!(noise.perlin(-4.2, 7.7).is_finite());
    assert!(noise.simplex(-4.2, 7.7).is_finite());
    assert!((noise.fbm(0.0, 0.0, 0, 2.0, 0.5)).abs() < 1e-12);
}
