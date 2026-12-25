#[test]
fn ray_hits_sphere_front_surface() {
    let sphere = Shape::Sphere {
        center: Vec3::new(0.0, 0.0, -5.0),
        radius: 1.0,
        color: Vec3::new(1.0, 0.0, 0.0),
    };
    let ray = Ray {
        origin: Vec3::new(0.0, 0.0, 0.0),
        dir: Vec3::new(0.0, 0.0, -1.0),
    };
    let hit = intersect_shape(ray, &sphere, 0.001, 100.0).unwrap();
    assert!((hit.t - 4.0).abs() < 1e-9);
    assert!((hit.normal.z - 1.0).abs() < 1e-9);
}

#[test]
fn ray_misses_sphere_and_ignores_behind_origin() {
    let behind = Shape::Sphere {
        center: Vec3::new(0.0, 0.0, 5.0),
        radius: 1.0,
        color: Vec3::new(0.0, 1.0, 0.0),
    };
    let ray = Ray {
        origin: Vec3::new(0.0, 0.0, 0.0),
        dir: Vec3::new(0.0, 0.0, -1.0),
    };
    assert!(intersect_shape(ray, &behind, 0.001, 100.0).is_none());

    let off = Ray {
        origin: Vec3::new(0.0, 3.0, 0.0),
        dir: Vec3::new(0.0, 0.0, -1.0),
    };
    assert!(intersect_shape(off, &behind, 0.001, 100.0).is_none());
}

#[test]
fn closest_hit_selects_nearer_sphere() {
    let scene = [
        Shape::Sphere {
            center: Vec3::new(0.0, 0.0, -10.0),
            radius: 1.0,
            color: Vec3::new(0.0, 0.0, 1.0),
        },
        Shape::Sphere {
            center: Vec3::new(0.0, 0.0, -4.0),
            radius: 1.0,
            color: Vec3::new(1.0, 0.0, 0.0),
        },
    ];
    let ray = Ray {
        origin: Vec3::new(0.0, 0.0, 0.0),
        dir: Vec3::new(0.0, 0.0, -1.0),
    };
    let hit = closest_hit(ray, &scene, 0.001, 100.0).unwrap();
    assert!((hit.t - 3.0).abs() < 1e-9);
    assert_eq!(hit.color, Vec3::new(1.0, 0.0, 0.0));
}

#[test]
fn trace_ray_shades_diffuse_and_sky() {
    let scene = [Shape::Sphere {
        center: Vec3::new(0.0, 0.0, -5.0),
        radius: 1.0,
        color: Vec3::new(1.0, 0.5, 0.0),
    }];
    let hit_ray = Ray {
        origin: Vec3::new(0.0, 0.0, 0.0),
        dir: Vec3::new(0.0, 0.0, -1.0),
    };
    let lit = trace_ray(hit_ray, &scene, Vec3::new(0.0, 0.0, 1.0));
    assert!((lit.x - 1.0).abs() < 1e-9);
    let dark = trace_ray(hit_ray, &scene, Vec3::new(0.0, 0.0, -1.0));
    assert!((dark.x - 0.1).abs() < 1e-9);

    let miss_ray = Ray {
        origin: Vec3::new(0.0, 0.0, 0.0),
        dir: Vec3::new(0.0, 1.0, 0.0),
    };
    let sky = trace_ray(miss_ray, &scene, Vec3::new(0.0, 1.0, 0.0));
    assert!((sky.z - 1.0).abs() < 1e-9);
}
