use super::*;

fn square() -> Vec<Vec<f64>> {
    vec![
        vec![0.0, 1.0, 2f64.sqrt(), 1.0],
        vec![1.0, 0.0, 1.0, 2f64.sqrt()],
        vec![2f64.sqrt(), 1.0, 0.0, 1.0],
        vec![1.0, 2f64.sqrt(), 1.0, 0.0],
    ]
}

#[test]
fn held_karp_solves_square_and_small_random_instances() {
    let d = square();
    let (cost, order) = held_karp(&d).unwrap();
    assert!((cost - 4.0).abs() < 1e-9);
    assert_eq!(order.len(), 4);
    assert_eq!(order[0], 0);
    assert!((tour_length(&d, &order) - cost).abs() < 1e-9);
    let mut seen = order.clone(); seen.sort_unstable();
    assert_eq!(seen, vec![0, 1, 2, 3]);
    assert_eq!(held_karp(&[]), None);
    assert_eq!(held_karp(&[vec![0.0]]), Some((0.0, vec![0])));
}

#[test]
fn held_karp_matches_brute_force_on_asymmetric_ish_small_graph() {
    let n = 5;
    let mut d = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i != j { d[i][j] = (((i * 7 + j * 13) % 19) as f64) + 1.0; }
        }
    }
    let (best, _) = held_karp(&d).unwrap();
    let mut brute = f64::INFINITY;
    let mut perm = vec![1usize, 2, 3, 4];
    fn heap_perm(k: usize, perm: &mut Vec<usize>, d: &[Vec<f64>], best: &mut f64) {
        if k == 1 {
            let mut order = vec![0usize];
            order.extend(perm.iter().copied());
            let c = tour_length(d, &order);
            if c < *best { *best = c; }
            return;
        }
        heap_perm(k - 1, perm, d, best);
        for i in 0..k - 1 {
            if k % 2 == 0 { perm.swap(i, k - 1); } else { perm.swap(0, k - 1); }
            heap_perm(k - 1, perm, d, best);
        }
    }
    heap_perm(4, &mut perm, &d, &mut brute);
    assert!((best - brute).abs() < 1e-9, "held-karp {best} brute {brute}");
}

#[test]
fn two_opt_improves_or_preserves_and_keeps_zero_start() {
    let d = square();
    let identity = vec![0, 1, 2, 3];
    let (cost, order) = two_opt(&d, identity.clone());
    assert!(cost <= tour_length(&d, &identity) + 1e-9);
    assert_eq!(order[0], 0);
    assert!((cost - tour_length(&d, &order)).abs() < 1e-9);
    let nn = nearest_neighbor_tour(&d, 0);
    assert_eq!(nn.len(), 4);
    let (opt, _) = held_karp(&d).unwrap();
    let (two, _) = two_opt(&d, vec![0, 2, 1, 3]);
    assert!(two <= tour_length(&d, &[0, 2, 1, 3]) + 1e-9);
    assert!(two >= opt - 1e-9);
}
