fn unit_cube_frustum() -> Frustum {
    Frustum {
        planes: [
            Plane { normal: Vec3::new(1.0, 0.0, 0.0), d: 1.0 },
            Plane { normal: Vec3::new(-1.0, 0.0, 0.0), d: 1.0 },
            Plane { normal: Vec3::new(0.0, 1.0, 0.0), d: 1.0 },
            Plane { normal: Vec3::new(0.0, -1.0, 0.0), d: 1.0 },
            Plane { normal: Vec3::new(0.0, 0.0, 1.0), d: 1.0 },
            Plane { normal: Vec3::new(0.0, 0.0, -1.0), d: 1.0 },
        ],
    }
}

#[test]
fn draw_args_layout_is_20_bytes() {
    assert_eq!(std::mem::size_of::<DrawIndexedIndirectArgs>(), 20);
}

#[test]
fn frustum_culling_inside_overlapping_outside() {
    let f = unit_cube_frustum();
    let inside = Aabb::from_center_half(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.5));
    let overlap = Aabb::from_center_half(Vec3::new(1.2, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.5));
    let outside = Aabb::from_center_half(Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.5));

    assert!(f.intersects_aabb(&inside));
    assert!(f.intersects_aabb(&overlap));
    assert!(!f.intersects_aabb(&outside));
}

#[test]
fn cull_and_build_draws_preserves_instance_ids() {
    let f = unit_cube_frustum();
    let instances = [
        MeshInstance {
            bounds: Aabb::from_center_half(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.2, 0.2, 0.2)),
            index_count: 36,
            first_index: 0,
            base_vertex: 0,
        },
        MeshInstance {
            bounds: Aabb::from_center_half(Vec3::new(10.0, 0.0, 0.0), Vec3::new(0.2, 0.2, 0.2)),
            index_count: 12,
            first_index: 36,
            base_vertex: 8,
        },
        MeshInstance {
            bounds: Aabb::from_center_half(Vec3::new(-1.1, 0.0, 0.0), Vec3::new(0.2, 0.2, 0.2)),
            index_count: 24,
            first_index: 48,
            base_vertex: 16,
        },
    ];
    let draws = cull_and_build_draws(&f, &instances);
    assert_eq!(draws.len(), 2);
    assert_eq!(draws[0].first_instance, 0);
    assert_eq!(draws[0].index_count, 36);
    assert_eq!(draws[1].first_instance, 2);
    assert_eq!(draws[1].base_vertex, 16);
}
