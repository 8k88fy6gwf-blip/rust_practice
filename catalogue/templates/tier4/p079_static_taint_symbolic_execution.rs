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
    let _ = expr;
    todo!("recursively simplify symbolic expression")
}

/// Evaluates a symbolic expression under a concrete variable environment.
pub fn eval(expr: &SymExpr, env: &BTreeMap<String, i64>) -> Result<i64, SymError> {
    let _ = (expr, env);
    todo!("evaluate expression tree, returning UnboundVar or DivisionByZero on error")
}

/// Collects all variable names occurring in `expr`.
pub fn free_vars(expr: &SymExpr) -> BTreeSet<String> {
    let _ = expr;
    todo!("collect variable names in expression")
}

/// Returns true if the simplified expression still depends on any tainted variable.
pub fn is_tainted(expr: &SymExpr, tainted_vars: &BTreeSet<String>) -> bool {
    let _ = (expr, tainted_vars);
    todo!("simplify expression and check intersection with tainted_vars")
}
