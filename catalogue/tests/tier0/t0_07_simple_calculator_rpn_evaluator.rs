#[test]
fn evaluates_standard_rpn_expressions() {
    assert!((eval_rpn("3 4 + 2 *").unwrap() - 14.0).abs() < 1e-9);
    assert!((eval_rpn("10 3 - 2 /").unwrap() - 3.5).abs() < 1e-9);
    assert!((eval_rpn("-4 2.5 *").unwrap() - (-10.0)).abs() < 1e-9);
    assert!((eval_rpn("42").unwrap() - 42.0).abs() < 1e-9);
}

#[test]
fn detects_divide_by_zero() {
    assert_eq!(eval_rpn("5 0 /"), Err(CalcError::DivideByZero));
}

#[test]
fn detects_syntax_and_stack_errors() {
    assert_eq!(eval_rpn("   "), Err(CalcError::EmptyExpression));
    assert_eq!(eval_rpn("3 +"), Err(CalcError::StackUnderflow));
    assert_eq!(eval_rpn("3 4 5 +"), Err(CalcError::TooManyOperands));
    assert_eq!(
        eval_rpn("3 foo +"),
        Err(CalcError::InvalidToken("foo".to_string()))
    );
}

#[test]
fn token_from_str_works() {
    assert_eq!("*".parse::<Token>(), Ok(Token::Mul));
    assert_eq!("3.25".parse::<Token>(), Ok(Token::Number(3.25)));
    assert!(matches!("NaN".parse::<Token>(), Err(CalcError::InvalidToken(_))));
}
