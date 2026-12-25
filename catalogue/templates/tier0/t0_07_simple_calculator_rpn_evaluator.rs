//! Project 0.07: Simple Calculator & RPN Evaluator.
//!
//! Tokenize and evaluate Reverse Polish Notation expressions with explicit
//! error variants for invalid tokens, underflow, leftover operands, and
//! division by zero.

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Number(f64),
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    EmptyExpression,
    InvalidToken(String),
    StackUnderflow,
    DivideByZero,
    TooManyOperands,
}

impl FromStr for Token {
    type Err = CalcError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let _ = s;
        todo!()
    }
}

/// Evaluate a whitespace-separated Reverse Polish Notation expression.
pub fn eval_rpn(expr: &str) -> Result<f64, CalcError> {
    let _ = expr;
    todo!()
}
