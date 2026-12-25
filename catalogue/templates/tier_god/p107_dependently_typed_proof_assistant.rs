//! Project 107: Dependently Typed Proof Assistant & Verified Code Extractor
//!
//! Pure-`std` simply-typed lambda calculus kernel with `Nat`, `Bool`, and
//! function types (`Arrow`), static type checking, and beta-normalization.

/// Types in the minimal proof-assistant kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ty {
    Nat,
    Bool,
    Arrow(Box<Ty>, Box<Ty>),
}

/// Expressions in the typed lambda calculus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Var(String),
    Nat(u64),
    Bool(bool),
    Add(Box<Expr>, Box<Expr>),
    IsZero(Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Lam {
        param: String,
        param_ty: Ty,
        body: Box<Expr>,
    },
    App(Box<Expr>, Box<Expr>),
}

/// Type-checking errors returned by the trusted kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    UnboundVar(String),
    TypeMismatch { expected: Ty, found: Ty },
    NotAFunction(Ty),
}

/// Type-checks `expr` under typing environment `env`.
pub fn typecheck(env: &[(String, Ty)], expr: &Expr) -> Result<Ty, TypeError> {
    let _ = (env, expr);
    todo!("implement bidirectional/structural type checking")
}

/// Evaluates `expr` via call-by-value beta reduction up to `max_steps`.
pub fn normalize(expr: &Expr, max_steps: usize) -> Expr {
    let _ = (expr, max_steps);
    todo!("reduce redexes and primitive operations")
}
