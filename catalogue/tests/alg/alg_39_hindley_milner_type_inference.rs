#[test]
fn unifies_arrow_types_and_resolves_transitively() {
    let mut u = Unifier::new();
    let a = u.fresh_var();
    let b = u.fresh_var();
    let c = u.fresh_var();

    // (a -> b) ~ (Int -> (c -> Bool))
    let t1 = Type::Arrow(Box::new(a.clone()), Box::new(b.clone()));
    let t2 = Type::Arrow(
        Box::new(Type::Int),
        Box::new(Type::Arrow(Box::new(c.clone()), Box::new(Type::Bool))),
    );
    u.unify(&t1, &t2).unwrap();
    u.unify(&c, &a).unwrap();

    assert_eq!(u.resolve(&a), Type::Int);
    assert_eq!(
        u.resolve(&b),
        Type::Arrow(Box::new(Type::Int), Box::new(Type::Bool))
    );
}

#[test]
fn occurs_check_rejects_self_referential_type() {
    let mut u = Unifier::new();
    let a = u.fresh_var();
    let arrow = Type::Arrow(Box::new(a.clone()), Box::new(Type::Int));
    let err = u.unify(&a, &arrow).unwrap_err();
    assert!(matches!(err, UnifyError::OccursCheck(0, _)));
}

#[test]
fn mismatch_reports_error() {
    let mut u = Unifier::new();
    assert!(matches!(
        u.unify(&Type::Int, &Type::Bool),
        Err(UnifyError::Mismatch(Type::Int, Type::Bool))
    ));
}
