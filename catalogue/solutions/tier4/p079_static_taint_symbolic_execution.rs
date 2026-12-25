//! Project 79: Static Taint & Symbolic Execution Engine
//!
//! Symbolic arithmetic expression tree with algebraic simplification, concrete
//! evaluation, free-variable extraction, and taint propagation analysis.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymExpr {
    Const(i64),
    Var(String),
    Neg(Box<SymExpr>),
    Add(Box<SymExpr>, Box<SymExpr>),
    Sub(Box<SymExpr>, Box<SymExpr>),
    Mul(Box<SymExpr>, Box<SymExpr>),
    Div(Box<SymExpr>, Box<SymExpr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymError {
    UnboundVar(String),
    DivisionByZero,
}

/// Simplifies constants and algebraic identities (`x+0`, `x-0`, `x*1`, `x*0`, `x-x`, `--x`).
pub fn simplify(expr: &SymExpr) -> SymExpr {
    match expr {
        SymExpr::Const(_) | SymExpr::Var(_) => expr.clone(),
        SymExpr::Neg(inner) => match simplify(inner) {
            SymExpr::Const(c) => SymExpr::Const(c.wrapping_neg()),
            SymExpr::Neg(x) => *x,
            other => SymExpr::Neg(Box::new(other)),
        },
        SymExpr::Add(a, b) => match (simplify(a), simplify(b)) {
            (SymExpr::Const(x), SymExpr::Const(y)) => SymExpr::Const(x.wrapping_add(y)),
            (SymExpr::Const(0), r) => r,
            (l, SymExpr::Const(0)) => l,
            (l, r) => SymExpr::Add(Box::new(l), Box::new(r)),
        },
        SymExpr::Sub(a, b) => match (simplify(a), simplify(b)) {
            (SymExpr::Const(x), SymExpr::Const(y)) => SymExpr::Const(x.wrapping_sub(y)),
            (l, SymExpr::Const(0)) => l,
            (l, r) if l == r => SymExpr::Const(0),
            (l, r) => SymExpr::Sub(Box::new(l), Box::new(r)),
        },
        SymExpr::Mul(a, b) => match (simplify(a), simplify(b)) {
            (SymExpr::Const(x), SymExpr::Const(y)) => SymExpr::Const(x.wrapping_mul(y)),
            (SymExpr::Const(0), _) | (_, SymExpr::Const(0)) => SymExpr::Const(0),
            (SymExpr::Const(1), r) => r,
            (l, SymExpr::Const(1)) => l,
            (l, r) => SymExpr::Mul(Box::new(l), Box::new(r)),
        },
        SymExpr::Div(a, b) => match (simplify(a), simplify(b)) {
            (SymExpr::Const(x), SymExpr::Const(y)) if y != 0 => SymExpr::Const(x.wrapping_div(y)),
            (l, SymExpr::Const(1)) => l,
            (l, r) => SymExpr::Div(Box::new(l), Box::new(r)),
        },
    }
}

/// Evaluates a symbolic expression under a concrete variable environment.
pub fn eval(expr: &SymExpr, env: &BTreeMap<String, i64>) -> Result<i64, SymError> {
    match expr {
        SymExpr::Const(c) => Ok(*c),
        SymExpr::Var(name) => env
            .get(name)
            .copied()
            .ok_or_else(|| SymError::UnboundVar(name.clone())),
        SymExpr::Neg(inner) => Ok(eval(inner, env)?.wrapping_neg()),
        SymExpr::Add(a, b) => Ok(eval(a, env)?.wrapping_add(eval(b, env)?)),
        SymExpr::Sub(a, b) => Ok(eval(a, env)?.wrapping_sub(eval(b, env)?)),
        SymExpr::Mul(a, b) => Ok(eval(a, env)?.wrapping_mul(eval(b, env)?)),
        SymExpr::Div(a, b) => {
            let lhs = eval(a, env)?;
            let rhs = eval(b, env)?;
            if rhs == 0 {
                Err(SymError::DivisionByZero)
            } else {
                Ok(lhs.wrapping_div(rhs))
            }
        }
    }
}

fn collect_vars(expr: &SymExpr, out: &mut BTreeSet<String>) {
    match expr {
        SymExpr::Const(_) => {}
        SymExpr::Var(name) => {
            out.insert(name.clone());
        }
        SymExpr::Neg(inner) => collect_vars(inner, out),
        SymExpr::Add(a, b)
        | SymExpr::Sub(a, b)
        | SymExpr::Mul(a, b)
        | SymExpr::Div(a, b) => {
            collect_vars(a, out);
            collect_vars(b, out);
        }
    }
}

/// Collects all variable names occurring in `expr`.
pub fn free_vars(expr: &SymExpr) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    collect_vars(expr, &mut out);
    out
}

/// Returns true if the simplified expression still depends on any tainted variable.
pub fn is_tainted(expr: &SymExpr, tainted_vars: &BTreeSet<String>) -> bool {
    let s = simplify(expr);
    !free_vars(&s).is_disjoint(tainted_vars)
}
