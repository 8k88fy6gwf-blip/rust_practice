//! Project 87: Self-Hosting Systems Programming Language Compiler
//!
//! Pure-`std` type checker for a simply-typed functional expression language
//! supporting integers, booleans, conditionals, `let` bindings, lambdas, and application.

use std::collections::HashMap;

/// Static types in the toy language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
    Fn(Box<Type>, Box<Type>),
}

/// Abstract syntax tree for expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Bool(bool),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    If {
        cond: Box<Expr>,
        then_br: Box<Expr>,
        else_br: Box<Expr>,
    },
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    Lam {
        param: String,
        param_ty: Type,
        body: Box<Expr>,
    },
    App(Box<Expr>, Box<Expr>),
}

/// Errors produced by the type checker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    UnboundVar(String),
    Mismatch { expected: Type, found: Type },
    NotCallable(Type),
}

/// Type-checks `expr` under lexical environment `env`.
pub fn type_check(env: &HashMap<String, Type>, expr: &Expr) -> Result<Type, TypeError> {
    let _ = (env, expr);
    todo!("implement recursive simply-typed expression type checker")
}
