#[derive(Debug, PartialEq)]
struct Pos(f32, f32);
#[derive(Debug, PartialEq)]
struct Vel(f32, f32);

#[test]
fn spawn_groups_entities_by_archetype() {
    let mut world = World::new();
    let e1 = world.spawn_pair(Pos(0.0, 0.0), Vel(1.0, 2.0));
    let e2 = world.spawn_pair(Pos(5.0, 5.0), Vel(-1.0, 0.0));
    let e3 = world.spawn_one(Pos(9.0, 9.0));

    assert_eq!(world.archetype_count(), 2);
    assert_eq!(world.alive_count(), 3);
    assert_eq!(world.query_one::<Pos>().len(), 3);
    assert_eq!(world.get::<Vel>(e3), None);
    assert_eq!(world.get::<Pos>(e1), Some(&Pos(0.0, 0.0)));
    assert_eq!(world.get::<Pos>(e2), Some(&Pos(5.0, 5.0)));
}

#[test]
fn query_pair_mut_updates_matching_entities() {
    let mut world = World::new();
    let e1 = world.spawn_pair(Pos(1.0, 2.0), Vel(3.0, -1.0));
    let e2 = world.spawn_one(Pos(10.0, 10.0));
    world.query_pair_mut::<Pos, Vel>(|_, p, v| {
        p.0 += v.0;
        p.1 += v.1;
    });
    assert_eq!(world.get::<Pos>(e1), Some(&Pos(4.0, 1.0)));
    assert_eq!(world.get::<Pos>(e2), Some(&Pos(10.0, 10.0)));
}

#[test]
fn despawn_invalidates_stale_handles_and_updates_moved_rows() {
    let mut world = World::new();
    let e1 = world.spawn_one(Pos(1.0, 0.0));
    let e2 = world.spawn_one(Pos(2.0, 0.0));
    assert!(world.despawn(e1));
    assert!(!world.despawn(e1));
    assert_eq!(world.get::<Pos>(e1), None);
    assert_eq!(world.get::<Pos>(e2), Some(&Pos(2.0, 0.0)));

    let e3 = world.spawn_one(Pos(3.0, 0.0));
    assert_ne!(e3, e1);
    assert_eq!(world.alive_count(), 2);
    assert_eq!(world.get::<Pos>(e1), None);
    assert_eq!(world.get::<Pos>(e3), Some(&Pos(3.0, 0.0)));
}
