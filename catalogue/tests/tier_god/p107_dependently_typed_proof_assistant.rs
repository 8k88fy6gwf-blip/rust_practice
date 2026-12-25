#[test]
fn typechecks_and_normalizes_lambda_application() {
    let inc = Expr::Lam {
        param: "x".into(),
        param_ty: Ty::Nat,
        body: Box::new(Expr::Add(Box::new(Expr::Var("x".into())), Box::new(Expr::Nat(1)))),
    };
    let app = Expr::App(Box::new(inc), Box::new(Expr::Nat(41)));
    assert_eq!(typecheck(&[], &app), Ok(Ty::Nat));
    assert_eq!(normalize(&app, 16), Expr::Nat(42));
}

#[test]
fn rejects_ill_typed_expressions() {
    let bad_add = Expr::Add(Box::new(Expr::Nat(1)), Box::new(Expr::Bool(true)));
    assert_eq!(
        typecheck(&[], &bad_add),
        Err(TypeError::TypeMismatch { expected: Ty::Nat, found: Ty::Bool })
    );
    let not_fn = Expr::App(Box::new(Expr::Nat(5)), Box::new(Expr::Nat(1)));
    assert_eq!(typecheck(&[], &not_fn), Err(TypeError::NotAFunction(Ty::Nat)));
    assert_eq!(
        typecheck(&[], &Expr::Var("missing".into())),
        Err(TypeError::UnboundVar("missing".into()))
    );
}

#[test]
fn type_preservation_across_conditional_reduction() {
    let e = Expr::If(
        Box::new(Expr::IsZero(Box::new(Expr::Nat(0)))),
        Box::new(Expr::Nat(10)),
        Box::new(Expr::Add(Box::new(Expr::Nat(1)), Box::new(Expr::Nat(2)))),
    );
    let ty_before = typecheck(&[], &e).unwrap();
    let v = normalize(&e, 16);
    assert_eq!(v, Expr::Nat(10));
    assert_eq!(typecheck(&[], &v).unwrap(), ty_before);
}
