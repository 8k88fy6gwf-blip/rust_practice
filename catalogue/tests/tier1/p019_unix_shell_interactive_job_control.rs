#[test]
fn parses_quotes_and_escapes() {
    let toks = tokenize_shell(r#"echo "hello \"world\"" 'a|b' foo\ bar"#).unwrap();
    assert_eq!(
        toks,
        vec![
            ShellToken::Word("echo".into()),
            ShellToken::Word("hello \"world\"".into()),
            ShellToken::Word("a|b".into()),
            ShellToken::Word("foo bar".into()),
        ]
    );
}

#[test]
fn parses_pipeline_with_redirections_and_background() {
    let p = parse_pipeline("cat < in.txt | grep rust >> out.log &").unwrap();
    assert!(p.background);
    assert_eq!(p.commands.len(), 2);
    assert_eq!(p.commands[0].args, vec!["cat"]);
    assert_eq!(p.commands[0].redirects, vec![Redirect::Stdin("in.txt".into())]);
    assert_eq!(p.commands[1].args, vec!["grep", "rust"]);
    assert_eq!(p.commands[1].redirects, vec![Redirect::Append("out.log".into())]);
}

#[test]
fn rejects_invalid_syntax() {
    assert!(tokenize_shell("echo 'unterminated").is_err());
    assert!(tokenize_shell("echo \"unterminated").is_err());
    assert!(parse_pipeline("| ls").is_err());
    assert!(parse_pipeline("ls |").is_err());
    assert!(parse_pipeline("echo hi >").is_err());
    assert!(parse_pipeline("ls & pwd").is_err());
}
