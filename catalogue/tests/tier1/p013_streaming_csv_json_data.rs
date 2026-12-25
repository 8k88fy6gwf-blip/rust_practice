#[test]
fn parses_quoted_commas_and_escaped_quotes() {
    let row = parse_csv_line(r#"alice,"hello, ""world""",42"#).unwrap();
    assert_eq!(row, vec!["alice", "hello, \"world\"", "42"]);
}

#[test]
fn parses_multiline_quoted_field_and_crlf() {
    let doc = "name,note\r\nbob,\"line1\nline2\"\r\n";
    let rows = parse_csv(doc).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], vec!["name", "note"]);
    assert_eq!(rows[1], vec!["bob", "line1\nline2"]);
}

#[test]
fn preserves_empty_and_trailing_fields() {
    assert_eq!(parse_csv_line("a,,c,").unwrap(), vec!["a", "", "c", ""]);
    assert!(parse_csv("").unwrap().is_empty());
}

#[test]
fn rejects_unterminated_quote_and_trailing_garbage() {
    assert_eq!(parse_csv(r#""unclosed"#), Err(CsvError::UnterminatedQuote));
    assert!(matches!(
        parse_csv(r#""ok"extra"#),
        Err(CsvError::UnexpectedCharAfterQuote('e'))
    ));
}
