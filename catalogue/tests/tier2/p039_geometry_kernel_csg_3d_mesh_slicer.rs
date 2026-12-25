#[test]
fn sdf_primitives_and_csg_booleans() {
    let s1 = Sdf::Sphere { center: Vec3::new(0.0, 0.0, 0.0), radius: 1.0 };
    let s2 = Sdf::Sphere { center: Vec3::new(1.0, 0.0, 0.0), radius: 1.0 };
    assert!((eval_sdf(&s1, Vec3::new(0.0, 0.0, 0.0)) - (-1.0)).abs() < 1e-5);
    assert!((eval_sdf(&s1, Vec3::new(2.0, 0.0, 0.0)) - 1.0).abs() < 1e-5);

    let u = Sdf::Union(Box::new(s1.clone()), Box::new(s2.clone()));
    assert!(eval_sdf(&u, Vec3::new(1.5, 0.0, 0.0)) < 0.0);

    let inter = Sdf::Intersect(Box::new(s1.clone()), Box::new(s2.clone()));
    assert!(eval_sdf(&inter, Vec3::new(0.5, 0.0, 0.0)) < 0.0);
    assert!(eval_sdf(&inter, Vec3::new(1.5, 0.0, 0.0)) > 0.0);

    let sub = Sdf::Subtract(Box::new(s1), Box::new(s2));
    assert!(eval_sdf(&sub, Vec3::new(-0.5, 0.0, 0.0)) < 0.0);
    assert!(eval_sdf(&sub, Vec3::new(0.5, 0.0, 0.0)) > 0.0);
}

#[test]
fn sdf_normal_points_outward() {
    let sphere = Sdf::Sphere { center: Vec3::new(0.0, 0.0, 0.0), radius: 2.0 };
    let n = sdf_normal(&sphere, Vec3::new(0.0, 2.0, 0.0));
    assert!(n.x.abs() < 1e-3);
    assert!((n.y - 1.0).abs() < 1e-3);
    assert!(n.z.abs() < 1e-3);
}

#[test]
fn marching_squares_cases_and_interpolation() {
    assert_eq!(marching_squares_case(1.0, 1.0, 1.0, 1.0, 0.0), 0);
    assert_eq!(marching_squares_case(-1.0, -1.0, -1.0, -1.0, 0.0), 15);
    assert_eq!(marching_squares_case(-1.0, 1.0, -1.0, 1.0, 0.0), 5);
    assert_eq!(marching_squares_segments(-1.0, 1.0, -1.0, 1.0, 0.0).len(), 2);

    let segs = marching_squares_segments(-1.0, 1.0, 1.0, -1.0, 0.0);
    assert_eq!(segs.len(), 1);
    assert!((segs[0].0 .0 - 0.5).abs() < 1e-5);
    assert!((segs[0].1 .0 - 0.5).abs() < 1e-5);
}
