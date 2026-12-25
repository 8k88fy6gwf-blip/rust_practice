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

fn expect_eq(expected: Type, found: Type) -> Result<(), TypeError> {
    if expected == found {
        Ok(())
    } else {
        Err(TypeError::Mismatch { expected, found })
    }
}

/// Type-checks `expr` under lexical environment `env`.
pub fn type_check(env: &HashMap<String, Type>, expr: &Expr) -> Result<Type, TypeError> {
    match expr {
        Expr::Int(_) => Ok(Type::Int),
        Expr::Bool(_) => Ok(Type::Bool),
        Expr::Var(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| TypeError::UnboundVar(name.clone())),
        Expr::Add(a, b) => {
            expect_eq(Type::Int, type_check(env, a)?)?;
            expect_eq(Type::Int, type_check(env, b)?)?;
            Ok(Type::Int)
        }
        Expr::Eq(a, b) => {
            let ta = type_check(env, a)?;
            let tb = type_check(env, b)?;
            expect_eq(ta, tb)?;
            Ok(Type::Bool)
        }
        Expr::If {
            cond,
            then_br,
            else_br,
        } => {
            expect_eq(Type::Bool, type_check(env, cond)?)?;
            let tt = type_check(env, then_br)?;
            let te = type_check(env, else_br)?;
            expect_eq(tt.clone(), te)?;
            Ok(tt)
        }
        Expr::Let { name, value, body } => {
            let val_ty = type_check(env, value)?;
            let mut next = env.clone();
            next.insert(name.clone(), val_ty);
            type_check(&next, body)
        }
        Expr::Lam {
            param,
            param_ty,
            body,
        } => {
            let mut next = env.clone();
            next.insert(param.clone(), param_ty.clone());
            let ret_ty = type_check(&next, body)?;
            Ok(Type::Fn(Box::new(param_ty.clone()), Box::new(ret_ty)))
        }
        Expr::App(func, arg) => {
            let f_ty = type_check(env, func)?;
            let a_ty = type_check(env, arg)?;
            match f_ty {
                Type::Fn(param_ty, ret_ty) => {
                    expect_eq(*param_ty, a_ty)?;
                    Ok(*ret_ty)
                }
                other => Err(TypeError::NotCallable(other)),
            }
        }
    }
}
