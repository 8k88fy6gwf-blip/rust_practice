#[test]
fn aabb_slab_hit_and_miss() {
    let box_ = Aabb {
        min: [1.0, -1.0, -1.0],
        max: [3.0, 1.0, 1.0],
    };
    let hit_ray = Ray {
        orig: [0.0, 0.0, 0.0],
        dir: [1.0, 0.0, 0.0],
    };
    assert_eq!(box_.intersect(&hit_ray, 0.0, 100.0), Some((1.0, 3.0)));

    let miss_ray = Ray {
        orig: [0.0, 5.0, 0.0],
        dir: [1.0, 0.0, 0.0],
    };
    assert_eq!(box_.intersect(&miss_ray, 0.0, 100.0), None);
}

#[test]
fn aabb_handles_negative_direction() {
    let box_ = Aabb {
        min: [-4.0, -1.0, -1.0],
        max: [-2.0, 1.0, 1.0],
    };
    let ray = Ray {
        orig: [0.0, 0.0, 0.0],
        dir: [-1.0, 0.0, 0.0],
    };
    assert_eq!(box_.intersect(&ray, 0.0, 10.0), Some((2.0, 4.0)));
}

#[test]
fn bvh_finds_only_intersected_primitives() {
    let prims = vec![
        (
            0,
            Aabb {
                min: [2.0, -1.0, -1.0],
                max: [3.0, 1.0, 1.0],
            },
        ),
        (
            1,
            Aabb {
                min: [10.0, 10.0, 10.0],
                max: [11.0, 11.0, 11.0],
            },
        ),
        (
            2,
            Aabb {
                min: [6.0, -0.5, -0.5],
                max: [7.0, 0.5, 0.5],
            },
        ),
    ];
    let bvh = BvhNode::build(prims).unwrap();
    let ray = Ray {
        orig: [0.0, 0.0, 0.0],
        dir: [1.0, 0.0, 0.0],
    };
    let mut hits = Vec::new();
    bvh.query_hits(&ray, 0.0, 100.0, &mut hits);
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(hits, vec![(0, 2.0), (2, 6.0)]);
}
