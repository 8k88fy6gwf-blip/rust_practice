//! Exact rational arithmetic and symbolic differentiation with simplification.

use std::fmt;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs(); b = b.abs();
    while b != 0 { let t = a % b; a = b; b = t; }
    a.max(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational { pub num: i64, pub den: i64 }

impl Rational {
    pub fn new(num: i64, den: i64) -> Option<Self> {
        if den == 0 { return None; }
        let sign = if den < 0 { -1 } else { 1 };
        let g = gcd(num, den);
        Some(Self { num: sign * (num / g), den: (sign * den / g).abs() })
    }
    pub fn from_int(n: i64) -> Self { Self { num: n, den: 1 } }
    pub fn is_zero(self) -> bool { self.num == 0 }
    pub fn add(self, o: Rational) -> Rational {
        Rational::new(self.num * o.den + o.num * self.den, self.den * o.den).unwrap()
    }
    pub fn sub(self, o: Rational) -> Rational {
        Rational::new(self.num * o.den - o.num * self.den, self.den * o.den).unwrap()
    }
    pub fn mul(self, o: Rational) -> Rational {
        Rational::new(self.num * o.num, self.den * o.den).unwrap()
    }
    pub fn div(self, o: Rational) -> Option<Rational> {
        if o.num == 0 { None } else { Rational::new(self.num * o.den, self.den * o.num) }
    }
    pub fn pow(self, exp: i32) -> Option<Rational> {
        let mut base = if exp < 0 { Rational::from_int(1).div(self)? } else { self };
        let mut e = exp.unsigned_abs();
        let mut acc = Rational::from_int(1);
        while e > 0 {
            if e & 1 == 1 { acc = acc.mul(base); }
            base = base.mul(base);
            e >>= 1;
        }
        let _ = &mut base;
        Some(acc)
    }
    pub fn to_f64(self) -> f64 { self.num as f64 / self.den as f64 }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 { write!(f, "{}", self.num) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(Rational),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, i32),
    Neg(Box<Expr>),
}

pub fn simplify(expr: Expr) -> Expr {
    use Expr::*;
    match expr {
        Add(a, b) => {
            let (a, b) = (simplify(*a), simplify(*b));
            match (a, b) {
                (Const(x), Const(y)) => Const(x.add(y)),
                (Const(x), other) if x.is_zero() => other,
                (other, Const(x)) if x.is_zero() => other,
                (a, b) => Add(Box::new(a), Box::new(b)),
            }
        }
        Sub(a, b) => {
            let (a, b) = (simplify(*a), simplify(*b));
            match (a, b) {
                (Const(x), Const(y)) => Const(x.sub(y)),
                (other, Const(x)) if x.is_zero() => other,
                (a, b) => Sub(Box::new(a), Box::new(b)),
            }
        }
        Mul(a, b) => {
            let (a, b) = (simplify(*a), simplify(*b));
            match (a, b) {
                (Const(x), Const(y)) => Const(x.mul(y)),
                (Const(x), _) if x.is_zero() => Const(x),
                (_, Const(x)) if x.is_zero() => Const(x),
                (Const(x), other) if x == Rational::from_int(1) => other,
                (other, Const(x)) if x == Rational::from_int(1) => other,
                (a, b) => Mul(Box::new(a), Box::new(b)),
            }
        }
        Div(a, b) => {
            let (a, b) = (simplify(*a), simplify(*b));
            match (a, b) {
                (Const(x), Const(y)) => x.div(y).map(Const).unwrap_or(Div(Box::new(Const(x)), Box::new(Const(y)))),
                (a, Const(x)) if x == Rational::from_int(1) => a,
                (a, b) => Div(Box::new(a), Box::new(b)),
            }
        }
        Pow(a, n) => {
            let a = simplify(*a);
            match (a, n) {
                (Const(x), e) => x.pow(e).map(Const).unwrap_or_else(|| Pow(Box::new(Const(x)), e)),
                (other, 0) => { let _ = other; Const(Rational::from_int(1)) }
                (other, 1) => other,
                (a, e) => Pow(Box::new(a), e),
            }
        }
        Neg(a) => match simplify(*a) {
            Const(x) => Const(Rational::from_int(-1).mul(x)),
            other => Neg(Box::new(other)),
        },
        other => other,
    }
}

pub fn diff(expr: &Expr, var: &str) -> Expr {
    use Expr::*;
    let d = |e: &Expr| Box::new(diff(e, var));
    match expr {
        Const(_) => Const(Rational::from_int(0)),
        Var(name) => Const(Rational::from_int(if name == var { 1 } else { 0 })),
        Add(a, b) => Add(d(a), d(b)),
        Sub(a, b) => Sub(d(a), d(b)),
        Mul(a, b) => Add(Box::new(Mul(d(a), Box::new((**b).clone()))), Box::new(Mul(Box::new((**a).clone()), d(b)))),
        Div(a, b) => Div(
            Box::new(Sub(Box::new(Mul(d(a), Box::new((**b).clone()))), Box::new(Mul(Box::new((**a).clone()), d(b))))),
            Box::new(Pow(Box::new((**b).clone()), 2)),
        ),
        Pow(a, n) => {
            if *n == 0 { Const(Rational::from_int(0)) }
            else {
                let coeff = Const(Rational::from_int(*n as i64));
                Add(Box::new(coeff), Box::new(Const(Rational::from_int(0))));
                Mul(
                    Box::new(Mul(Box::new(Const(Rational::from_int(*n as i64))), Box::new(Pow(Box::new((**a).clone()), *n - 1)))),
                    d(a),
                )
            }
        }
        Neg(a) => Neg(d(a)),
    }
}

pub fn eval(expr: &Expr, var: &str, x: Rational) -> Option<Rational> {
    use Expr::*;
    Some(match expr {
        Const(c) => *c,
        Var(name) => if name == var { x } else { return None; },
        Add(a, b) => eval(a, var, x)?.add(eval(b, var, x)?),
        Sub(a, b) => eval(a, var, x)?.sub(eval(b, var, x)?),
        Mul(a, b) => eval(a, var, x)?.mul(eval(b, var, x)?),
        Div(a, b) => eval(a, var, x)?.div(eval(b, var, x)?)?,
        Pow(a, n) => eval(a, var, x)?.pow(*n)?,
        Neg(a) => Rational::from_int(-1).mul(eval(a, var, x)?),
    })
}
