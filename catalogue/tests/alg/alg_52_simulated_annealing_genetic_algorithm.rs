#[test]
fn simulated_annealing_is_deterministic_and_optimizes() {
    let cost = |p: &[usize]| -> f64 {
        p.iter().enumerate().map(|(i, &v)| (v as f64 - (p.len() - 1 - i) as f64).abs()).sum()
    };
    let (a, ca) = simulated_annealing(8, cost, 4000, 7, 10.0, 0.01);
    let (b, cb) = simulated_annealing(8, cost, 4000, 7, 10.0, 0.01);
    assert_eq!(a, b);
    assert!((ca - cb).abs() < 1e-12);
    let initial = cost(&[0,1,2,3,4,5,6,7]);
    assert!(ca < initial, "sa cost {ca} >= initial {initial}");
    let mut seen = a.clone(); seen.sort_unstable();
    assert_eq!(seen, (0..8).collect::<Vec<_>>());
}

#[test]
fn genetic_algorithm_improves_and_is_reproducible() {
    let target = [1u8, 0, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0];
    let fitness = |g: &[u8]| g.iter().zip(target).filter(|(a, b)| **a as u8 == *b).count() as f64;
    let (g1, f1) = genetic_algorithm(40, 12, 60, 123, fitness);
    let (g2, f2) = genetic_algorithm(40, 12, 60, 123, fitness);
    assert_eq!(g1, g2);
    assert_eq!(f1, f2);
    assert!(f1 >= 10.0, "genetic algorithm score {f1}");
    assert_eq!(g1.len(), 12);
}

#[test]
fn edge_cases_single_gene_and_zero_generations() {
    let (g, f) = genetic_algorithm(4, 1, 0, 1, |x| if x[0] == 1 { 1.0 } else { 0.0 });
    assert_eq!(g.len(), 1);
    assert!(f == 0.0 || f == 1.0);
    let (p, c) = simulated_annealing(1, |_| 3.0, 10, 1, 1.0, 0.1);
    assert_eq!(p, vec![0]);
    assert_eq!(c, 3.0);
}
