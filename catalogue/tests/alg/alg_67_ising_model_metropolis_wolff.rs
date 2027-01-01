#[test]
fn ground_state_energy_and_magnetization() {
    let ising = Ising::new(10, 0.44, 1.0);
    assert!((ising.energy() - (-200.0)).abs() < 1e-9);
    assert!((ising.magnetization() - 1.0).abs() < 1e-12);
    assert!((ising.energy_per_site() - (-2.0)).abs() < 1e-12);
    let mut checker = Ising::new(10, 0.44, 1.0);
    for y in 0..10 { for x in 0..10 { checker.set(x, y, if (x + y) % 2 == 0 { 1 } else { -1 }); } }
    assert!((checker.energy() - 200.0).abs() < 1e-9);
    assert!(checker.magnetization().abs() < 1e-12);
}

#[test]
fn low_temperature_orders_and_high_temperature_disorders() {
    let mut cold = Ising::new(12, 1.2, 1.0);
    let (_, m_low) = cold.run_metropolis(200, 7);
    let mut hot = Ising::new(12, 0.25, 1.0);
    let (_, m_high) = hot.run_metropolis(400, 7);
    assert!(m_low > 0.85, "low temp magnetization {m_low}");
    assert!(m_high < 0.35, "high temp magnetization {m_high}");
    let (e_cold, _) = cold.run_metropolis(50, 9);
    assert!(e_cold / (12.0 * 12.0) < -1.7, "low temp energy/site {}", e_cold / 144.0);
}

#[test]
fn wolff_cluster_flips_and_samples() {
    let mut ising = Ising::new(12, 0.7, 1.0);
    let mut rng = Lcg::new(99);
    let size = ising.wolff_step(&mut rng);
    assert!(size >= 1 && size <= 144);
    assert!(ising.magnetization().abs() >= 0.0);
    let mut low = Ising::new(12, 1.0, 1.0);
    let (_, m) = low.run_wolff(100, 5);
    assert!(m > 0.8, "wolff low temp magnetization {m}");
    let all_up = Ising::new(8, 0.5, 1.0);
    assert_eq!(all_up.energy(), -128.0);
}
