//! Project 03 — Zero-Copy Tokenizer & Expression Parser
//!
//! Lexes arithmetic expressions into tokens borrowing directly from the input
//! string, then parses and evaluates them via recursive descent.

/// A zero-copy token borrowing its slice from the source input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Int,
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind,
    pub lexeme: &'a str,
    pub offset: usize,
}

/// Abstract syntax tree for integer arithmetic expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Neg(Box<Expr>),
    BinOp {
        op: TokenKind,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

/// Errors produced during lexing, parsing, or evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprError {
    UnexpectedChar(char, usize),
    UnexpectedToken(String),
    UnexpectedEof,
    DivisionByZero,
    InvalidInt(String),
}

/// Tokenizes `input` into a `Vec<Token<'a>>` without copying lexeme text.
pub fn tokenize<'a>(input: &'a str) -> Result<Vec<Token<'a>>, ExprError> {
    todo!("scan whitespace, digits, and single-char operators/parens")
}

/// Parses an arithmetic expression respecting precedence (`* /` over `+ -`) and unary `-`.
pub fn parse_expr(input: &str) -> Result<Expr, ExprError> {
    todo!("tokenize then run recursive descent parser")
}

/// Evaluates an `Expr` tree, returning `ExprError::DivisionByZero` on `/ 0`.
pub fn eval_expr(expr: &Expr) -> Result<i64, ExprError> {
    todo!("recursively evaluate Expr nodes")
}
