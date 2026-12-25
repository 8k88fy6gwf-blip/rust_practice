#[test]
fn builds_symbol_index_and_resolves_goto_definition() {
    let src = "let alpha = 1;\nlet beta = alpha + 2;\n";
    let idx = DocumentIndex::build(src);
    assert_eq!(idx.definitions().len(), 2);
    assert!(idx.diagnostics().is_empty());

    let def_alpha = &idx.definitions()[0];
    assert_eq!(def_alpha.name, "alpha");
    assert_eq!(def_alpha.span.line, 1);
    assert_eq!(def_alpha.span.col, 5);

    let ref_offset = src.rfind("alpha").unwrap() + 2;
    assert_eq!(idx.goto_definition(ref_offset), Some(&def_alpha.span));
}

#[test]
fn reports_undefined_identifier_diagnostics() {
    let src = "let x = 1;\nlet y = x + missing;\n";
    let idx = DocumentIndex::build(src);
    assert_eq!(idx.diagnostics().len(), 1);
    assert!(idx.diagnostics()[0].message.contains("missing"));
    assert_eq!(idx.diagnostics()[0].span.line, 2);
}

#[test]
fn prefix_completion_returns_sorted_matches() {
    let src = "let foo_bar = 1;\nlet foo_alpha = 2;\nlet baz = 3;\n";
    let idx = DocumentIndex::build(src);
    assert_eq!(idx.complete_prefix("foo"), vec!["foo_alpha", "foo_bar"]);
    assert!(idx.complete_prefix("qux").is_empty());
}
