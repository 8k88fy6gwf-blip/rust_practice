#[test]
fn equilibrium_is_fixed_point_and_conserves_mass() {
    let mut lbm = Lbm::new(16, 12, 1.0, 0.05, -0.02);
    let before = lbm.f.clone();
    let rho0 = lbm.total_mass();
    lbm.step(1.0);
    assert!((lbm.total_mass() - rho0).abs() < 1e-10);
    for (a, b) in before.iter().flatten().zip(lbm.f.iter().flatten()) {
        assert!((a - b).abs() < 1e-12);
    }
    let (rho, ux, uy) = lbm.macroscopic(3, 4);
    assert!((rho - 1.0).abs() < 1e-12);
    assert!((ux - 0.05).abs() < 1e-12 && (uy + 0.02).abs() < 1e-12);
}

#[test]
fn perturbed_flow_conserves_mass_and_momentum() {
    let mut lbm = Lbm::new(20, 20, 1.0, 0.0, 0.0);
    for y in 0..20 {
        for x in 0..20 {
            let ux = 0.05 * (2.0 * std::f64::consts::PI * y as f64 / 20.0).sin();
            lbm.set_equilibrium(x, y, 1.0 + 0.01 * (2.0 * std::f64::consts::PI * x as f64 / 20.0).sin(), ux, 0.0);
        }
    }
    let m0 = lbm.total_mass();
    let (px0, py0) = lbm.total_momentum();
    lbm.step_n(0.8, 20);
    assert!((lbm.total_mass() - m0).abs() / m0 < 1e-10);
    assert!((lbm.total_momentum().0 - px0).abs() / px0.abs().max(1.0) < 1e-8);
    assert!((lbm.total_momentum().1 - py0).abs() < 1e-8);
}

#[test]
fn viscous_shear_mode_decays() {
    let n = 32;
    let make = || {
        let mut lbm = Lbm::new(n, n, 1.0, 0.0, 0.0);
        for y in 0..n {
            for x in 0..n {
                let ux = 0.02 * (2.0 * std::f64::consts::PI * y as f64 / n as f64).sin();
                lbm.set_equilibrium(x, y, 1.0, ux, 0.0);
            }
        }
        lbm
    };
    let amp = |l: &Lbm| -> f64 {
        let mut s = 0.0;
        for y in 0..n { s += l.macroscopic(0, y).1 * (2.0 * std::f64::consts::PI * y as f64 / n as f64).sin(); }
        s / n as f64
    };
    let mut slow = make();
    let mut fast = make();
    let a0 = amp(&slow);
    slow.step_n(0.3, 15);
    fast.step_n(1.5, 15);
    let a_slow = amp(&slow);
    let a_fast = amp(&fast);
    assert!(a_slow > 0.0 && a_slow < a0);
    assert!(a_slow < a_fast, "lower omega has higher viscosity and decays more: slow {a_slow} fast {a_fast}");
    assert!(a_fast > 0.0);
}
