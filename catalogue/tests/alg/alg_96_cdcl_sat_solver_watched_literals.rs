use std::collections::HashSet;

#[test]
fn solves_sat_and_verifies_model() {
    let clauses = vec![
        vec![1, 2], vec![-1, 3], vec![-2, -3], vec![4, -3], vec![-4, 1],
    ];
    let model = solve_cnf(4, &clauses).expect("SAT");
    assert_eq!(model.len(), 4);
    assert!(satisfies(&clauses, &model));
    // Unit clauses and implication chain.
    let chain = vec![vec![1], vec![-1, 2], vec![-2, 3], vec![-3, 4]];
    let m = solve_cnf(4, &chain).unwrap();
    assert_eq!(m, vec![true, true, true, true]);
    let mut cnf = Cnf::new(2);
    cnf.add_clause(vec![1, 2]);
    assert!(satisfies(&cnf.clauses, &cnf_solve(&cnf).unwrap()));
}

#[test]
fn detects_unsat_and_unit_conflicts() {
    // (x1 v x2) & (x1 v ~x2) & (~x1 v x2) & (~x1 v ~x2)
    let clauses = vec![vec![1, 2], vec![1, -2], vec![-1, 2], vec![-1, -2]];
    assert!(solve_cnf(2, &clauses).is_none());
    assert!(solve_cnf(2, &[vec![1], vec![-1]]).is_none());
    assert!(solve_cnf(2, &[vec![1, -1], vec![2], vec![-2]]).is_none());
    // Empty clause.
    assert!(solve_cnf(1, &[vec![]]).is_none());
}

#[test]
fn php_3_to_2_is_unsat_and_learned_unit_or_backjump_works() {
    // Pigeonhole principle: 3 pigeons, 2 holes, 6 vars x_{p,h} = p*2+h+1.
    let mut clauses: Vec<Vec<i32>> = Vec::new();
    for p in 0..3 {
        clauses.push(vec![(2 * p + 1) as i32, (2 * p + 2) as i32]);
    }
    for h in 0..2 {
        for p1 in 0..3 {
            for p2 in p1 + 1..3 {
                let v1 = (2 * p1 + h + 1) as i32;
                let v2 = (2 * p2 + h + 1) as i32;
                clauses.push(vec![-v1, -v2]);
            }
        }
    }
    assert!(solve_cnf(6, &clauses).is_none());
    // Two pigeons, two holes is satisfiable.
    let sat: Vec<Vec<i32>> = clauses.iter().filter_map(|c| {
        let vars: HashSet<i32> = c.iter().map(|l| l.abs()).collect();
        if vars.iter().all(|&v| v <= 4) { Some(c.clone()) } else { None }
    }).collect();
    let model = solve_cnf(4, &sat).unwrap();
    assert!(satisfies(&sat, &model));
    // Large satisfiable chain exercises propagation/backjumping.
    let mut chain = vec![vec![1]];
    for i in 2..=30 { chain.push(vec![-(i - 1), i]); chain.push(vec![(i - 1), -i]); }
    let m = solve_cnf(30, &chain).unwrap();
    assert!(satisfies(&chain, &m));
}
