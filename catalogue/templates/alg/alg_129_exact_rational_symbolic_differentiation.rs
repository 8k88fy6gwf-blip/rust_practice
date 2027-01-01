//! Starter for exact rational arithmetic and symbolic differentiation.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational { pub num: i64, pub den: i64 }
impl Rational {
    pub fn new(num: i64, den: i64) -> Option<Self> { todo!() }
    pub fn from_int(n: i64) -> Self { todo!() }
    pub fn add(self, o: Rational) -> Rational { todo!() }
    pub fn sub(self, o: Rational) -> Rational { todo!() }
    pub fn mul(self, o: Rational) -> Rational { todo!() }
    pub fn div(self, o: Rational) -> Option<Rational> { todo!() }
    pub fn pow(self, exp: i32) -> Option<Rational> { todo!() }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(Rational), Var(String), Add(Box<Expr>, Box<Expr>), Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>), Div(Box<Expr>, Box<Expr>), Pow(Box<Expr>, i32), Neg(Box<Expr>),
}
pub fn simplify(expr: Expr) -> Expr { todo!() }
pub fn diff(expr: &Expr, var: &str) -> Expr { todo!() }
pub fn eval(expr: &Expr, var: &str, x: Rational) -> Option<Rational> { todo!() }
