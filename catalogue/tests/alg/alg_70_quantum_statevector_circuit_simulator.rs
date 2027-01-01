fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }

#[test]
fn bell_state_correlations_and_measurement_collapse() {
    let mut qc = QuantumCircuit::new(2);
    qc.h(0);
    qc.cnot(0, 1);
    let probs = qc.probabilities();
    assert!(close(probs[0], 0.5) && close(probs[3], 0.5));
    assert!(probs[1].abs() < 1e-12 && probs[2].abs() < 1e-12);
    assert!(close(qc.norm(), 1.0));
    // Z0*Z1 correlation is +1 for |00> and |11>.
    let zz: f64 = qc.probabilities().iter().enumerate().map(|(i, &p)| {
        let z0 = if i & 1 == 0 { 1.0 } else { -1.0 };
        let z1 = if i & 2 == 0 { 1.0 } else { -1.0 };
        z0 * z1 * p
    }).sum();
    assert!(close(zz, 1.0));
    assert!(qc.expectation_z(0).abs() < 1e-12);
    let mut rng = Lcg::new(7);
    let outcome = qc.measure(0, &mut rng);
    let p = qc.probabilities();
    if outcome == 0 { assert!(close(p[0], 1.0)); } else { assert!(close(p[3], 1.0)); }
    let qc2 = {
        let mut c = QuantumCircuit::new(2);
        c.h(0); c.cnot(0, 1); c
    };
    let mut r1 = Lcg::new(11);
    let mut r2 = Lcg::new(11);
    let mut a = qc2.clone();
    let mut b = qc2;
    assert_eq!(a.measure(1, &mut r1), b.measure(1, &mut r2));
}

#[test]
fn gates_and_rotations_are_unitary() {
    let mut qc = QuantumCircuit::new(3);
    qc.h(0); qc.x(1); qc.s(2);
    qc.ry(1, 0.7); qc.rx(0, 1.1); qc.rz(2, -0.4);
    qc.t(1); qc.y(0); qc.cz(0, 2); qc.swap(1, 2);
    assert!(close(qc.norm(), 1.0));
    let mut single = QuantumCircuit::new(1);
    single.rx(0, std::f64::consts::PI);
    let p = single.probabilities();
    assert!(p[1] > 0.999999 && p[0] < 1e-9);
    let mut double = QuantumCircuit::new(1);
    double.h(0); double.h(0);
    let p2 = double.probabilities();
    assert!(close(p2[0], 1.0));
}

#[test]
fn ghz_state_and_phase_kickback() {
    let mut ghz = QuantumCircuit::new(3);
    ghz.h(0); ghz.cnot(0, 1); ghz.cnot(1, 2);
    let p = ghz.probabilities();
    assert!(close(p[0], 0.5) && close(p[7], 0.5));
    for i in 1..7 { assert!(p[i].abs() < 1e-12); }
    // Phase kickback: |-> target flips with controlled phase.
    let mut qc = QuantumCircuit::new(2);
    qc.x(1); qc.h(1); qc.h(0); qc.phase(1, 0.0);
    qc.cz(0, 1);
    let p2 = qc.probabilities();
    let expected = 0.25;
    assert!(p2.iter().all(|v| (v - expected).abs() < 1e-9));
}
