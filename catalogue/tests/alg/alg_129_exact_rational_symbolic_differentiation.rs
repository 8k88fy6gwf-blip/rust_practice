use super::*;

fn c(n: i64) -> Expr { Expr::Const(Rational::from_int(n)) }
fn x() -> Expr { Expr::Var("x".into()) }
fn add(a: Expr, b: Expr) -> Expr { Expr::Add(Box::new(a), Box::new(b)) }
fn mul(a: Expr, b: Expr) -> Expr { Expr::Mul(Box::new(a), Box::new(b)) }
fn pow(a: Expr, n: i32) -> Expr { Expr::Pow(Box::new(a), n) }

#[test]
fn rationals_normalize_and_divide() {
    let a = Rational::new(2, 4).unwrap();
    assert_eq!(a, Rational::new(1, 2).unwrap());
    let b = Rational::new(1, -3).unwrap();
    assert_eq!(b, Rational::new(-1, 3).unwrap());
    assert_eq!(a.add(b), Rational::new(1, 6).unwrap());
    assert_eq!(a.mul(b), Rational::new(-1, 6).unwrap());
    assert_eq!(a.div(Rational::from_int(0)), None);
    assert_eq!(Rational::new(2, 3).unwrap().pow(-2), Some(Rational::new(9, 4).unwrap()));
    assert_eq!(Rational::new(1, 0), None);
}

#[test]
fn differentiates_and_evaluates_polynomial() {
    // f(x) = x^3 + 2x; f'(2) = 3*4 + 2 = 14
    let f = add(pow(x(), 3), mul(c(2), x()));
    let d = simplify(diff(&f, "x"));
    let val = eval(&d, "x", Rational::from_int(2)).unwrap();
    assert_eq!(val, Rational::from_int(14));
    let universal = eval(&simplify(c(7).clone()), "x", Rational::from_int(123)).unwrap();
    assert_eq!(universal, Rational::from_int(7));
}

#[test]
fn quotient_rule_product_rule_and_simplification() {
    // g(x) = (x^2 + 1)/(x + 1); g'(1) = (2*1*(2) - 2)/4 = 2/4 = 1/2
    let g = Expr::Div(Box::new(add(pow(x(), 2), c(1))), Box::new(add(x(), c(1))));
    let dg = simplify(diff(&g, "x"));
    let val = eval(&dg, "x", Rational::from_int(1)).unwrap();
    assert_eq!(val, Rational::new(1, 2).unwrap());
    let folded = simplify(add(c(1), mul(c(2), c(3))));
    assert_eq!(folded, c(7));
    assert_eq!(simplify(mul(c(0), x())), c(0));
    assert!(eval(&Expr::Div(Box::new(c(1)), Box::new(x())), "x", Rational::from_int(0)).is_none());
}
