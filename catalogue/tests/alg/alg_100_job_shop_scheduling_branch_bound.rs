#[test]
fn solves_two_by_two_with_lower_bound_tight() {
    let inst = JobShop::new(vec![
        vec![(0, 2), (1, 1)],
        vec![(1, 2), (0, 1)],
    ]);
    let lb = inst.lower_bound();
    let (best, starts) = inst.solve();
    assert_eq!(lb, 3);
    assert_eq!(best, 3);
    assert!(inst.verify_schedule(&starts));
    assert_eq!(inst.makespan(&starts), Some(3));
}

#[test]
fn solves_cyclic_three_by_three_optimal_six() {
    let inst = JobShop::new(vec![
        vec![(0, 2), (1, 2), (2, 2)],
        vec![(1, 2), (2, 2), (0, 2)],
        vec![(2, 2), (0, 2), (1, 2)],
    ]);
    assert_eq!(inst.lower_bound(), 6);
    let (best, starts) = inst.solve();
    assert_eq!(best, 6);
    assert!(inst.verify_schedule(&starts));
    assert_eq!(inst.makespan(&starts), Some(6));
    assert_eq!(inst.num_machines(), 3);
    assert_eq!(inst.total_operations(), 9);
}

#[test]
fn verifier_rejects_overlaps_and_precedence_violations() {
    let inst = JobShop::new(vec![
        vec![(0, 2), (1, 1)],
        vec![(1, 2), (0, 1)],
    ]);
    let bad_overlap = vec![vec![1, 3], vec![0, 2]];
    assert!(!inst.verify_schedule(&bad_overlap));
    assert_eq!(inst.makespan(&bad_overlap), None);
    let bad_precedence = vec![vec![0, 0], vec![0, 3]];
    assert!(!inst.verify_schedule(&bad_precedence));
    assert!(JobShop::new(vec![]).jobs.is_empty());
    let empty = JobShop::new(vec![]);
    let (m, s) = empty.solve();
    assert_eq!(m, 0);
    assert!(s.is_empty());
}
