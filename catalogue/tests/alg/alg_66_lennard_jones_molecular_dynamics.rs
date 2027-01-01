fn two_particles(r: f64) -> Vec<Particle> {
    vec![
        Particle { pos: [0.0, 0.0, 0.0], vel: [0.0; 3], mass: 1.0 },
        Particle { pos: [r, 0.0, 0.0], vel: [0.0; 3], mass: 1.0 },
    ]
}

#[test]
fn lj_force_and_energy_equilibrium() {
    let r_eq = 2f64.powf(1.0 / 6.0);
    assert!(lj_force(r_eq, 1.0, 1.0).abs() < 1e-12);
    assert!(lj_potential(r_eq, 1.0, 1.0) > -1.0001 && lj_potential(r_eq, 1.0, 1.0) < -0.9999);
    assert!(lj_force(0.9, 1.0, 1.0) > 0.0);
    assert!(lj_force(1.5, 1.0, 1.0) < 0.0);
    let ps = two_particles(1.2);
    let f = forces(&ps, 1.0, 1.0);
    assert!(f[0][0] > 0.0);
    assert!((f[0][0] + f[1][0]).abs() < 1e-12);
    for d in 1..3 { assert_eq!(f[0][d], 0.0); }
}

#[test]
fn velocity_verlet_conserves_energy_and_thermostat_controls_temperature() {
    let dt = 0.001;
    let mut ps = vec![
        Particle { pos: [0.0, 0.0, 0.0], vel: [-0.2, 0.1, 0.0], mass: 1.0 },
        Particle { pos: [1.12, 0.0, 0.0], vel: [0.2, -0.1, 0.0], mass: 1.0 },
    ];
    let e0 = kinetic_energy(&ps) + total_potential(&ps, 1.0, 1.0, None);
    for _ in 0..300 { velocity_verlet_step(&mut ps, dt, 1.0, 1.0, None); }
    let e1 = kinetic_energy(&ps) + total_potential(&ps, 1.0, 1.0, None);
    assert!((e1 - e0).abs() / e0.abs().max(1.0) < 0.02, "energy drift {e0} -> {e1}");
    let target = 0.8;
    for _ in 0..500 {
        velocity_verlet_step(&mut ps, dt, 1.0, 1.0, None);
        berendsen_thermostat(&mut ps, target, 0.1, dt);
    }
    assert!((temperature(&ps) - target).abs() < 0.12, "temp {}", temperature(&ps));
    rescale_to_temperature(&mut ps, 0.25);
    assert!((temperature(&ps) - 0.25).abs() < 1e-9);
}

#[test]
fn periodic_minimum_image_wraps_interaction() {
    let mut ps = two_particles(0.15);
    ps[0].pos = [9.9, 0.0, 0.0];
    ps[1].pos = [0.1, 0.0, 0.0];
    let f_periodic = forces_with_box(&ps, 1.0, 1.0, Some(10.0));
    // Minimum image distance is 0.2, repulsive along -x for particle 0.
    assert!(f_periodic[0][0] < 0.0, "force {:?}", f_periodic[0]);
    assert!((f_periodic[0][0] + f_periodic[1][0]).abs() < 1e-12);
}
