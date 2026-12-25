//! Project 03 — Zero-Copy Tokenizer & Expression Parser — Reference Solution

/// Token category produced by the zero-copy lexer.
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

/// A zero-copy token borrowing its slice from the source input.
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
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = input[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Int,
                lexeme: &input[start..i],
                offset: start,
            });
            continue;
        }
        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            other => return Err(ExprError::UnexpectedChar(other, i)),
        };
        tokens.push(Token {
            kind,
            lexeme: &input[i..i + 1],
            offset: i,
        });
        i += 1;
    }

    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Token<'a>> {
        self.tokens.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<Token<'a>> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_add(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.parse_mul()?;
        while let Some(tok) = self.peek() {
            if matches!(tok.kind, TokenKind::Plus | TokenKind::Minus) {
                self.bump();
                let rhs = self.parse_mul()?;
                lhs = Expr::BinOp {
                    op: tok.kind,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            if matches!(tok.kind, TokenKind::Star | TokenKind::Slash) {
                self.bump();
                let rhs = self.parse_unary()?;
                lhs = Expr::BinOp {
                    op: tok.kind,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, ExprError> {
        if let Some(tok) = self.peek() {
            if tok.kind == TokenKind::Minus {
                self.bump();
                let inner = self.parse_unary()?;
                return Ok(Expr::Neg(Box::new(inner)));
            }
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, ExprError> {
        let tok = self.bump().ok_or(ExprError::UnexpectedEof)?;
        match tok.kind {
            TokenKind::Int => tok
                .lexeme
                .parse::<i64>()
                .map(Expr::Int)
                .map_err(|_| ExprError::InvalidInt(tok.lexeme.to_string())),
            TokenKind::LParen => {
                let expr = self.parse_add()?;
                match self.bump() {
                    Some(t) if t.kind == TokenKind::RParen => Ok(expr),
                    Some(t) => Err(ExprError::UnexpectedToken(t.lexeme.to_string())),
                    None => Err(ExprError::UnexpectedEof),
                }
            }
            _ => Err(ExprError::UnexpectedToken(tok.lexeme.to_string())),
        }
    }
}

/// Parses an arithmetic expression respecting precedence (`* /` over `+ -`) and unary `-`.
pub fn parse_expr(input: &str) -> Result<Expr, ExprError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let expr = parser.parse_add()?;
    if let Some(tok) = parser.peek() {
        return Err(ExprError::UnexpectedToken(tok.lexeme.to_string()));
    }
    Ok(expr)
}

/// Evaluates an `Expr` tree, returning `ExprError::DivisionByZero` on `/ 0`.
pub fn eval_expr(expr: &Expr) -> Result<i64, ExprError> {
    match expr {
        Expr::Int(v) => Ok(*v),
        Expr::Neg(inner) => Ok(-eval_expr(inner)?),
        Expr::BinOp { op, lhs, rhs } => {
            let l = eval_expr(lhs)?;
            let r = eval_expr(rhs)?;
            match op {
                TokenKind::Plus => Ok(l + r),
                TokenKind::Minus => Ok(l - r),
                TokenKind::Star => Ok(l * r),
                TokenKind::Slash => {
                    if r == 0 {
                        Err(ExprError::DivisionByZero)
                    } else {
                        Ok(l / r)
                    }
                }
                _ => unreachable!("invalid binary operator"),
            }
        }
    }
}
