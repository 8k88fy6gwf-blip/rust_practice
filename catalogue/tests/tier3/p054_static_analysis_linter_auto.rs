fn sample_call_doc() -> Doc {
    // fn(alpha, beta)
    let args = concat(
        text("alpha,"),
        concat(line(), text("beta")),
    );
    group(concat(
        text("call("),
        concat(nest(2, concat(line(), args)), concat(line(), text(")"))),
    ))
}

#[test]
fn group_flattens_when_within_width() {
    let doc = sample_call_doc();
    assert_eq!(render(&doc, 40), "call( alpha, beta )");
}

#[test]
fn group_breaks_and_indents_when_exceeding_width() {
    let doc = sample_call_doc();
    let out = render(&doc, 15);
    assert_eq!(out, "call(\n  alpha,\n  beta\n)");
}

#[test]
fn hardline_always_breaks() {
    let doc = group(concat(text("a"), concat(hardline(), nest(4, text("b")))));
    assert_eq!(render(&doc, 80), "a\nb");

    let nested = nest(2, concat(text("{"), concat(hardline(), text("x"))));
    assert_eq!(render(&nested, 80), "{\n  x");
}
