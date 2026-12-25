#[test]
fn ray_aabb_hit_and_miss_including_parallel_axis() {
    let box3 = Aabb {
        min: Vec3 { x: -1.0, y: -1.0, z: -1.0 },
        max: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
    };
    let hit = Ray {
        origin: Vec3 { x: 0.0, y: 0.0, z: -5.0 },
        dir: Vec3 { x: 0.0, y: 0.0, z: 1.0 },
    };
    let (t0, t1) = ray_aabb_intersect(&hit, &box3).unwrap();
    assert!((t0 - 4.0).abs() < 1e-9);
    assert!((t1 - 6.0).abs() < 1e-9);

    let miss = Ray {
        origin: Vec3 { x: 2.0, y: 0.0, z: -5.0 },
        dir: Vec3 { x: 0.0, y: 0.0, z: 1.0 },
    };
    assert!(ray_aabb_intersect(&miss, &box3).is_none());
}

#[test]
fn fresnel_schlick_matches_endpoints() {
    assert!((fresnel_schlick(1.0, 0.04) - 0.04).abs() < 1e-12);
    assert!((fresnel_schlick(0.0, 0.04) - 1.0).abs() < 1e-12);
    let mid = fresnel_schlick(0.5, 0.04);
    assert!(mid > 0.04 && mid < 1.0);
}

#[test]
fn ggx_ndf_peaks_at_aligned_half_vector() {
    let aligned = distribution_ggx(1.0, 0.3);
    let tilted = distribution_ggx(0.5, 0.3);
    assert!(aligned > tilted);
    assert!((aligned - (1.0 / (std::f64::consts::PI * 0.09_f64 * 0.09_f64))).abs() < 1e-6);
}

#[test]
fn smith_ggx_is_bounded_and_symmetric() {
    let g1 = geometry_smith_ggx(0.8, 0.4, 0.5);
    let g2 = geometry_smith_ggx(0.4, 0.8, 0.5);
    assert!((g1 - g2).abs() < 1e-12);
    assert!(g1 > 0.0 && g1 <= 1.0);
}
