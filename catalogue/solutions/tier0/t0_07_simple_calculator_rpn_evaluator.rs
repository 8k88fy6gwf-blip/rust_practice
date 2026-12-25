//! Project 0.07: Simple Calculator & RPN Evaluator — Reference Solution.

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
        match s {
            "+" => Ok(Token::Add),
            "-" => Ok(Token::Sub),
            "*" => Ok(Token::Mul),
            "/" => Ok(Token::Div),
            other => {
                let value: f64 = other
                    .parse()
                    .map_err(|_| CalcError::InvalidToken(other.to_string()))?;
                if !value.is_finite() {
                    return Err(CalcError::InvalidToken(other.to_string()));
                }
                Ok(Token::Number(value))
            }
        }
    }
}

pub fn eval_rpn(expr: &str) -> Result<f64, CalcError> {
    let mut stack: Vec<f64> = Vec::new();
    let mut saw_token = false;

    for part in expr.split_whitespace() {
        saw_token = true;
        match part.parse::<Token>()? {
            Token::Number(n) => stack.push(n),
            op => {
                let rhs = stack.pop().ok_or(CalcError::StackUnderflow)?;
                let lhs = stack.pop().ok_or(CalcError::StackUnderflow)?;
                let result = match op {
                    Token::Add => lhs + rhs,
                    Token::Sub => lhs - rhs,
                    Token::Mul => lhs * rhs,
                    Token::Div => {
                        if rhs == 0.0 {
                            return Err(CalcError::DivideByZero);
                        }
                        lhs / rhs
                    }
                    Token::Number(_) => unreachable!(),
                };
                stack.push(result);
            }
        }
    }

    if !saw_token {
        return Err(CalcError::EmptyExpression);
    }
    if stack.len() != 1 {
        return Err(CalcError::TooManyOperands);
    }
    Ok(stack[0])
}
