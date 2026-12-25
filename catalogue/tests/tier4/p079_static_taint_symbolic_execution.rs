use std::collections::{BTreeMap, BTreeSet};

fn v(name: &str) -> Box<SymExpr> {
    Box::new(SymExpr::Var(name.into()))
}
fn c(val: i64) -> Box<SymExpr> {
    Box::new(SymExpr::Const(val))
}

#[test]
fn evaluates_expression_and_reports_errors() {
    let expr = SymExpr::Add(
        Box::new(SymExpr::Mul(v("x"), c(3))),
        Box::new(SymExpr::Neg(v("y"))),
    );
    let mut env = BTreeMap::new();
    env.insert("x".into(), 5);
    assert_eq!(eval(&expr, &env), Err(SymError::UnboundVar("y".into())));
    env.insert("y".into(), 4);
    assert_eq!(eval(&expr, &env), Ok(11));

    let div0 = SymExpr::Div(v("x"), c(0));
    assert_eq!(eval(&div0, &env), Err(SymError::DivisionByZero));
}

#[test]
fn simplifies_constants_and_algebraic_identities() {
    let double_neg = SymExpr::Neg(Box::new(SymExpr::Neg(v("x"))));
    assert_eq!(simplify(&double_neg), SymExpr::Var("x".into()));

    let cancel = SymExpr::Sub(v("x"), v("x"));
    assert_eq!(simplify(&cancel), SymExpr::Const(0));

    let expr = SymExpr::Add(
        Box::new(SymExpr::Mul(v("x"), c(1))),
        Box::new(SymExpr::Sub(c(10), c(10))),
    );
    assert_eq!(simplify(&expr), SymExpr::Var("x".into()));
}

#[test]
fn taint_analysis_tracks_simplified_dependency() {
    let tainted: BTreeSet<String> = ["secret".to_string()].into_iter().collect();
    let leaked = SymExpr::Add(v("secret"), v("public"));
    assert!(is_tainted(&leaked, &tainted));

    let zeroed = SymExpr::Mul(v("secret"), c(0));
    assert!(!is_tainted(&zeroed, &tainted));

    let self_sub = SymExpr::Sub(v("secret"), v("secret"));
    assert!(!is_tainted(&self_sub, &tainted));
}
