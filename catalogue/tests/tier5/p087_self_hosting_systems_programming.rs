use std::collections::HashMap;

#[test]
fn type_checks_let_lambda_and_application() {
    let expr = Expr::Let {
        name: "inc".into(),
        value: Box::new(Expr::Lam {
            param: "x".into(),
            param_ty: Type::Int,
            body: Box::new(Expr::Add(
                Box::new(Expr::Var("x".into())),
                Box::new(Expr::Int(1)),
            )),
        }),
        body: Box::new(Expr::App(
            Box::new(Expr::Var("inc".into())),
            Box::new(Expr::Int(41)),
        )),
    };
    assert_eq!(type_check(&HashMap::new(), &expr), Ok(Type::Int));
}

#[test]
fn rejects_branch_and_condition_mismatches() {
    let bad_cond = Expr::If {
        cond: Box::new(Expr::Int(1)),
        then_br: Box::new(Expr::Int(2)),
        else_br: Box::new(Expr::Int(3)),
    };
    assert_eq!(
        type_check(&HashMap::new(), &bad_cond),
        Err(TypeError::Mismatch {
            expected: Type::Bool,
            found: Type::Int,
        })
    );
    let bad_branch = Expr::If {
        cond: Box::new(Expr::Bool(true)),
        then_br: Box::new(Expr::Int(2)),
        else_br: Box::new(Expr::Bool(false)),
    };
    assert_eq!(
        type_check(&HashMap::new(), &bad_branch),
        Err(TypeError::Mismatch {
            expected: Type::Int,
            found: Type::Bool,
        })
    );
}

#[test]
fn rejects_unbound_and_non_callable() {
    let env = HashMap::new();
    assert_eq!(
        type_check(&env, &Expr::Var("ghost".into())),
        Err(TypeError::UnboundVar("ghost".into()))
    );
    let call_int = Expr::App(Box::new(Expr::Int(5)), Box::new(Expr::Int(6)));
    assert_eq!(
        type_check(&env, &call_int),
        Err(TypeError::NotCallable(Type::Int))
    );
}
