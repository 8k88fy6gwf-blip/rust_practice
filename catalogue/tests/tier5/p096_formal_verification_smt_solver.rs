#[test]
fn solves_satisfiable_3sat_instance() {
    let cnf = vec![
        vec![1, 2, -3],
        vec![-1, 3],
        vec![-2, -3],
        vec![1, 2],
    ];
    let model = solve_dpll(3, &cnf).expect("formula should be SAT");
    assert!(verify_model(&cnf, &model));
}

#[test]
fn detects_unsatisfiable_formula() {
    let unsat = vec![
        vec![1, 2],
        vec![1, -2],
        vec![-1, 2],
        vec![-1, -2],
    ];
    assert_eq!(solve_dpll(2, &unsat), None);
}

#[test]
fn handles_unit_clause_chain_and_empty_clause() {
    let chain = vec![vec![1], vec![-1, 2], vec![-2, 3], vec![-3, 4]];
    let model = solve_dpll(4, &chain).unwrap();
    assert_eq!(model, vec![true, true, true, true]);
    assert!(verify_model(&chain, &model));

    assert_eq!(solve_dpll(1, &vec![vec![]]), None);
}
