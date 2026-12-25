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
    match expr {
        Expr::Var(name) => env
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, ty)| ty.clone())
            .ok_or_else(|| TypeError::UnboundVar(name.clone())),
        Expr::Nat(_) => Ok(Ty::Nat),
        Expr::Bool(_) => Ok(Ty::Bool),
        Expr::Add(a, b) => {
            let ta = typecheck(env, a)?;
            if ta != Ty::Nat {
                return Err(TypeError::TypeMismatch { expected: Ty::Nat, found: ta });
            }
            let tb = typecheck(env, b)?;
            if tb != Ty::Nat {
                return Err(TypeError::TypeMismatch { expected: Ty::Nat, found: tb });
            }
            Ok(Ty::Nat)
        }
        Expr::IsZero(e) => {
            let t = typecheck(env, e)?;
            if t != Ty::Nat {
                return Err(TypeError::TypeMismatch { expected: Ty::Nat, found: t });
            }
            Ok(Ty::Bool)
        }
        Expr::If(cond, then_e, else_e) => {
            let tc = typecheck(env, cond)?;
            if tc != Ty::Bool {
                return Err(TypeError::TypeMismatch { expected: Ty::Bool, found: tc });
            }
            let tt = typecheck(env, then_e)?;
            let te = typecheck(env, else_e)?;
            if tt != te {
                return Err(TypeError::TypeMismatch { expected: tt, found: te });
            }
            Ok(tt)
        }
        Expr::Lam { param, param_ty, body } => {
            let mut next_env = env.to_vec();
            next_env.push((param.clone(), param_ty.clone()));
            let body_ty = typecheck(&next_env, body)?;
            Ok(Ty::Arrow(Box::new(param_ty.clone()), Box::new(body_ty)))
        }
        Expr::App(func, arg) => {
            let tf = typecheck(env, func)?;
            let ta = typecheck(env, arg)?;
            match tf {
                Ty::Arrow(param_ty, ret_ty) => {
                    if *param_ty == ta {
                        Ok(*ret_ty)
                    } else {
                        Err(TypeError::TypeMismatch {
                            expected: *param_ty,
                            found: ta,
                        })
                    }
                }
                other => Err(TypeError::NotAFunction(other)),
            }
        }
    }
}

fn subst(expr: &Expr, var: &str, replacement: &Expr) -> Expr {
    match expr {
        Expr::Var(name) if name == var => replacement.clone(),
        Expr::Var(_) | Expr::Nat(_) | Expr::Bool(_) => expr.clone(),
        Expr::Add(a, b) => Expr::Add(
            Box::new(subst(a, var, replacement)),
            Box::new(subst(b, var, replacement)),
        ),
        Expr::IsZero(e) => Expr::IsZero(Box::new(subst(e, var, replacement))),
        Expr::If(c, t, e) => Expr::If(
            Box::new(subst(c, var, replacement)),
            Box::new(subst(t, var, replacement)),
            Box::new(subst(e, var, replacement)),
        ),
        Expr::Lam { param, param_ty, body } => {
            if param == var {
                expr.clone()
            } else {
                Expr::Lam {
                    param: param.clone(),
                    param_ty: param_ty.clone(),
                    body: Box::new(subst(body, var, replacement)),
                }
            }
        }
        Expr::App(f, a) => Expr::App(
            Box::new(subst(f, var, replacement)),
            Box::new(subst(a, var, replacement)),
        ),
    }
}

fn step(expr: &Expr) -> Option<Expr> {
    match expr {
        Expr::Add(a, b) => match (a.as_ref(), b.as_ref()) {
            (Expr::Nat(x), Expr::Nat(y)) => Some(Expr::Nat(x + y)),
            (Expr::Nat(_), _) => step(b).map(|nb| Expr::Add(a.clone(), Box::new(nb))),
            _ => step(a).map(|na| Expr::Add(Box::new(na), b.clone())),
        },
        Expr::IsZero(e) => match e.as_ref() {
            Expr::Nat(x) => Some(Expr::Bool(*x == 0)),
            _ => step(e).map(|ne| Expr::IsZero(Box::new(ne))),
        },
        Expr::If(c, t, e) => match c.as_ref() {
            Expr::Bool(true) => Some((**t).clone()),
            Expr::Bool(false) => Some((**e).clone()),
            _ => step(c).map(|nc| Expr::If(Box::new(nc), t.clone(), e.clone())),
        },
        Expr::App(f, a) => {
            if let Some(nf) = step(f) {
                return Some(Expr::App(Box::new(nf), a.clone()));
            }
            if let Some(na) = step(a) {
                return Some(Expr::App(f.clone(), Box::new(na)));
            }
            match f.as_ref() {
                Expr::Lam { param, body, .. } => Some(subst(body, param, a)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Evaluates `expr` via call-by-value beta reduction up to `max_steps`.
pub fn normalize(expr: &Expr, max_steps: usize) -> Expr {
    let mut cur = expr.clone();
    for _ in 0..max_steps {
        match step(&cur) {
            Some(next) => cur = next,
            None => break,
        }
    }
    cur
}
