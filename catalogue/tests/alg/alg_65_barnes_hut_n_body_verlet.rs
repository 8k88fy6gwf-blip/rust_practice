fn three_body_config() -> Vec<Body> {
    vec![
        Body { pos: Vec3::new(0.0, 0.0, 0.0), vel: Vec3::new(0.1, 0.0, 0.0), mass: 1.0 },
        Body { pos: Vec3::new(1.0, 0.0, 0.0), vel: Vec3::new(0.0, 0.2, 0.0), mass: 2.0 },
        Body { pos: Vec3::new(0.0, 1.2, 0.5), vel: Vec3::new(0.0, 0.0, -0.1), mass: 0.5 },
        Body { pos: Vec3::new(-0.7, 0.4, 1.1), vel: Vec3::new(0.05, -0.05, 0.0), mass: 1.5 },
    ]
}

#[test]
fn direct_force_matches_newton_and_is_antisymmetric() {
    let bodies = vec![
        Body { pos: Vec3::new(0.0, 0.0, 0.0), vel: Vec3::zero(), mass: 2.0 },
        Body { pos: Vec3::new(3.0, 0.0, 0.0), vel: Vec3::zero(), mass: 5.0 },
    ];
    let acc = direct_accelerations(&bodies, 0.0);
    // Body 0 is pulled toward +x with G*m1/r^2; body 1 toward -x with G*m0/r^2.
    assert!((acc[0].x - G * 5.0 / 9.0).abs() < 1e-12);
    assert!((acc[1].x + G * 2.0 / 9.0).abs() < 1e-12);
    // Momentum change must vanish: m0*a0 + m1*a1 == 0.
    let net = acc[0].scale(bodies[0].mass).add(acc[1].scale(bodies[1].mass));
    assert!(net.norm() < 1e-12);
}

#[test]
fn barnes_hut_matches_direct_and_octree_tracks_com() {
    let bodies = three_body_config();
    let direct = direct_accelerations(&bodies, 0.1);
    let exact = barnes_hut_accelerations(&bodies, 0.0, 0.1);
    for i in 0..bodies.len() {
        assert!(direct[i].sub(exact[i]).norm() < 1e-11);
    }
    // Loose opening angle still gives a useful approximation.
    let approx = barnes_hut_accelerations(&bodies, 0.8, 0.1);
    for i in 0..bodies.len() {
        let rel = direct[i].sub(approx[i]).norm() / direct[i].norm().max(1e-12);
        assert!(rel < 0.1, "body {i} relative force error {rel}");
    }
    let tree = Octree::build(&bodies);
    let total_mass: f64 = bodies.iter().map(|b| b.mass).sum();
    assert!((tree.total_mass() - total_mass).abs() < 1e-12);
    let com_expected = bodies
        .iter()
        .fold(Vec3::zero(), |acc, b| acc.add(b.pos.scale(b.mass)))
        .scale(1.0 / total_mass);
    assert!(tree.center_of_mass().sub(com_expected).norm() < 1e-12);
}

#[test]
fn velocity_verlet_conserves_momentum_and_energy() {
    let mut bodies = three_body_config();
    let p0 = total_momentum(&bodies);
    let e0 = total_energy(&bodies, 0.25);
    for _ in 0..200 {
        velocity_verlet_step(&mut bodies, 0.002, 0.25);
    }
    let p1 = total_momentum(&bodies);
    assert!(p1.sub(p0).norm() < 1e-11);
    let e1 = total_energy(&bodies, 0.25);
    assert!((e1 - e0).abs() / e0.abs().max(1.0) < 1e-5);
}

#[test]
fn circular_two_body_orbit_stays_bound() {
    let m = 1.0;
    let r = 1.0;
    let omega = (G * 2.0 * m / (r * r * r)).sqrt();
    let v = omega * r * 0.5;
    let mut bodies = vec![
        Body { pos: Vec3::new(-0.5, 0.0, 0.0), vel: Vec3::new(0.0, -v, 0.0), mass: m },
        Body { pos: Vec3::new(0.5, 0.0, 0.0), vel: Vec3::new(0.0, v, 0.0), mass: m },
    ];
    let e0 = total_energy(&bodies, 0.0);
    for _ in 0..400 {
        velocity_verlet_step(&mut bodies, 0.005, 0.0);
    }
    let sep = bodies[0].pos.sub(bodies[1].pos).norm();
    assert!((sep - r).abs() < 0.02, "orbit separation drifted to {sep}");
    let e1 = total_energy(&bodies, 0.0);
    assert!((e1 - e0).abs() < 1e-5);
    // Center of mass stays at rest.
    let com = bodies[0].pos.add(bodies[1].pos).scale(0.5);
    assert!(com.norm() < 1e-12);
}
