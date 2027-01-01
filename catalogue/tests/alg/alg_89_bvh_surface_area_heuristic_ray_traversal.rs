use std::f64::consts::PI;

fn quad_geom(offset: Vec3) -> Vec<Triangle> {
    let mut v = Vec::new();
    for i in 0..40u32 {
        let x = offset.x + (i % 8) as f64 * 0.4;
        let y = offset.y + (i / 8) as f64 * 0.4;
        let z = offset.z + ((i * 13) % 7) as f64 * 0.1;
        v.push(Triangle::new(Vec3::new(x, y, z), Vec3::new(x + 0.3, y, z), Vec3::new(x, y + 0.3, z + 0.05)));
    }
    v
}

#[test]
fn single_triangle_and_ray_aabb_intersection() {
    let tri = Triangle::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(2.0, 0.0, 5.0), Vec3::new(0.0, 2.0, 5.0));
    let ray = Ray { origin: Vec3::new(0.3, 0.3, 0.0), dir: Vec3::new(0.0, 0.0, 1.0) };
    let t = tri.intersect_ray(&ray).unwrap();
    assert!((t - 5.0).abs() < 1e-9);
    let miss = Ray { origin: Vec3::new(3.0, 3.0, 0.0), dir: Vec3::new(0.0, 0.0, 1.0) };
    assert!(tri.intersect_ray(&miss).is_none());
    let bb = tri.bbox();
    assert!(bb.intersect_ray(&ray, f64::INFINITY).is_some());
    assert!(bb.intersect_ray(&miss, f64::INFINITY).is_none());
    let bvh = Bvh::build(&[tri]);
    assert_eq!(bvh.trace(&ray).unwrap().0, 0);
}

#[test]
fn bvh_trace_matches_brute_force_for_scene() {
    let mut prims = quad_geom(Vec3::new(0.0, 0.0, 0.0));
    prims.extend(quad_geom(Vec3::new(10.0, 0.0, 0.0)));
    let bvh = Bvh::build(&prims);
    for i in 0..12 {
        let angle = (i as f64 / 12.0) * PI * 2.0;
        let ray = Ray {
            origin: Vec3::new(5.0 + angle.cos() * 3.0, 5.0 + angle.sin() * 3.0, -2.0),
            dir: Vec3::new(-(angle.cos()) * 0.5, -(angle.sin()) * 0.5, 1.0),
        };
        let a = bvh.trace(&ray);
        let b = bvh.trace_brute(&ray);
        match (a, b) {
            (Some((ia, ta)), Some((ib, tb))) => {
                assert!((ta - tb).abs() < 1e-9, "ray {i} t mismatch {ta} {tb}");
                // Nearest hit distance is unique in this scene; indices may tie only at identical t.
                assert_eq!(ia, ib, "ray {i}");
            }
            (None, None) => {}
            other => panic!("ray {i} mismatch {:?}", other),
        }
    }
    let miss = Ray { origin: Vec3::new(0.0, 0.0, 0.0), dir: Vec3::new(0.0, 1.0, 0.0) };
    assert!(bvh.trace(&miss).is_none());
}

#[test]
fn sah_build_reduces_cost_on_clustered_scene() {
    let mut prims = quad_geom(Vec3::new(0.0, 0.0, 0.0));
    prims.extend(quad_geom(Vec3::new(30.0, 30.0, 0.0)));
    let sah = Bvh::build_with_strategy(&prims, SplitStrategy::Sah);
    let med = Bvh::build_with_strategy(&prims, SplitStrategy::Median);
    let ray = Ray { origin: Vec3::new(0.1, 0.1, -1.0), dir: Vec3::new(0.0, 0.0, 1.0) };
    assert!(sah.trace(&ray).is_some());
    assert!(med.trace(&ray).is_some());
    assert!(sah.nodes.len() > 4 && med.nodes.len() > 4);
    assert!(sah.sah_cost() <= med.sah_cost() * 1.05, "sah {} median {}", sah.sah_cost(), med.sah_cost());
    assert_eq!(Bvh::build(&[]).trace(&ray), None);
}
