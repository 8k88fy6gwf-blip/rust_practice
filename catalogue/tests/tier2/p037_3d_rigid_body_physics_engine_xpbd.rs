#[test]
fn rigid_distance_constraint_preserves_length_under_gravity() {
    let mut world = XpbdWorld::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = world.add_particle(Vec3::new(0.0, 0.0, 0.0), 0.0);
    let bob = world.add_particle(Vec3::new(1.0, 0.0, 0.0), 1.0);
    world.add_distance_constraint(anchor, bob, 1.0, 0.0);

    for _ in 0..60 {
        world.step(1.0 / 60.0, 8);
    }
    let dist = world.particles[bob].pos.sub(world.particles[anchor].pos).len();
    assert!((dist - 1.0).abs() < 1e-2, "dist drifted to {dist}");
    assert!(world.particles[bob].pos.y < -0.1);
    assert_eq!(world.particles[anchor].pos, Vec3::ZERO);
}

#[test]
fn soft_constraint_stretches_more_than_stiff_constraint() {
    let run = |compliance: f32| {
        let mut w = XpbdWorld::new(Vec3::new(0.0, -10.0, 0.0));
        let a = w.add_particle(Vec3::ZERO, 0.0);
        let b = w.add_particle(Vec3::new(0.0, -1.0, 0.0), 1.0);
        w.add_distance_constraint(a, b, 1.0, compliance);
        for _ in 0..30 {
            w.step(1.0 / 60.0, 4);
        }
        w.particles[b].pos.sub(w.particles[a].pos).len()
    };
    let stiff = run(0.0);
    let soft = run(0.01);
    assert!(soft > stiff + 0.05, "soft={soft}, stiff={stiff}");
}

#[test]
fn free_fall_matches_kinematics() {
    let mut w = XpbdWorld::new(Vec3::new(0.0, -10.0, 0.0));
    let p = w.add_particle(Vec3::ZERO, 1.0);
    w.step(1.0, 1000);
    // y = 0.5 * g * t^2 = -5.0
    assert!((w.particles[p].pos.y - (-5.0)).abs() < 0.05);
}
