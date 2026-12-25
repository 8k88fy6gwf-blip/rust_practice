#[test]
fn tokens_borrow_source_slices() {
    let src = "12 + 345 * (6 - 7)";
    let toks = tokenize(src).unwrap();
    assert_eq!(toks.len(), 9);
    assert_eq!(toks[0].lexeme, "12");
    assert_eq!(toks[2].lexeme, "345");
    assert_eq!(toks[2].offset, 5);
    let base = src.as_ptr() as usize;
    let p = toks[2].lexeme.as_ptr() as usize;
    assert!(p >= base && p + 3 <= base + src.len());
}

#[test]
fn operator_precedence_and_parentheses() {
    assert_eq!(eval_expr(&parse_expr("2 + 3 * 4").unwrap()).unwrap(), 14);
    assert_eq!(eval_expr(&parse_expr("(2 + 3) * 4").unwrap()).unwrap(), 20);
    assert_eq!(eval_expr(&parse_expr("10 - 3 - 2").unwrap()).unwrap(), 5);
    assert_eq!(eval_expr(&parse_expr("20 / 4 * 3").unwrap()).unwrap(), 15);
}

#[test]
fn unary_minus_chains() {
    assert_eq!(eval_expr(&parse_expr("-5 + 3").unwrap()).unwrap(), -2);
    assert_eq!(eval_expr(&parse_expr("--7").unwrap()).unwrap(), 7);
    assert_eq!(eval_expr(&parse_expr("-(2 + 3) * -2").unwrap()).unwrap(), 10);
}

#[test]
fn errors_on_bad_syntax_and_div_zero() {
    assert!(matches!(tokenize("1 @ 2"), Err(ExprError::UnexpectedChar('@', 2))));
    assert!(parse_expr("(1 + 2").is_err());
    assert!(parse_expr("1 + 2)").is_err());
    assert_eq!(
        eval_expr(&parse_expr("8 / (4 - 4)").unwrap()),
        Err(ExprError::DivisionByZero)
    );
}
