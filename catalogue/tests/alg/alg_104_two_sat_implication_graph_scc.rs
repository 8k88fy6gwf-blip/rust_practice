#[test]
fn solves_satisfiable_formulas() {
    let clauses = vec![(1, 2), (-1, 3), (-2, -3), (4, -3)];
    let a = solve_2sat(4, &clauses).unwrap();
    assert!(satisfies(&clauses, &a));
    let unit = vec![(1, 1), (-1, 2), (-2, 3)];
    let b = solve_2sat(3, &unit).unwrap();
    assert_eq!(b, vec![true, true, true]);
    assert!(satisfies(&unit, &b));
}

#[test]
fn detects_unsatisfiable_2sat() {
    let clauses = vec![(1, 2), (1, -2), (-1, 2), (-1, -2)];
    assert!(solve_2sat(2, &clauses).is_none());
    assert!(solve_2sat(1, &[(1, 1), (-1, -1)]).is_none());
    assert!(satisfies(&[], &solve_2sat(2, &[]).unwrap()));
}

#[test]
fn implication_chain_and_alternatives() {
    let clauses = vec![(-1, 2), (-2, 3), (-3, -1)];
    let m = solve_2sat(3, &clauses).unwrap();
    assert!(satisfies(&clauses, &m));
    assert!(!m[0] || m[1]);
    assert!(!m[1] || m[2]);
    assert!(!m[2] || !m[0]);
}
