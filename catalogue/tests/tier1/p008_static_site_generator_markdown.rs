#[test]
fn parses_frontmatter_and_body_zero_copy() {
    let src = "---\ntitle: \"Hello Rust\"\ndate: 2026-01-01\n---\n# Body\n";
    let doc = parse_frontmatter(src).unwrap();
    assert_eq!(doc.frontmatter.get("title"), Some(&"Hello Rust"));
    assert_eq!(doc.frontmatter.get("date"), Some(&"2026-01-01"));
    assert_eq!(doc.body, "# Body\n");
}

#[test]
fn document_without_frontmatter_passes_through() {
    let src = "# Just Markdown\nHello\n";
    let doc = parse_frontmatter(src).unwrap();
    assert!(doc.frontmatter.is_empty());
    assert_eq!(doc.body, src);
}

#[test]
fn rejects_unterminated_and_malformed_frontmatter() {
    assert_eq!(
        parse_frontmatter("---\ntitle: oops\n"),
        Err(FrontmatterError::Unterminated)
    );
    assert!(matches!(
        parse_frontmatter("---\nno_colon_here\n---\n"),
        Err(FrontmatterError::InvalidLine(_))
    ));
}

#[test]
fn renders_headings_lists_inline_and_escapes_html() {
    let md = "# Title\n\nHello **world** and `x < y`!\n\n- one\n- two\n";
    let html = render_markdown(md);
    assert!(html.contains("<h1>Title</h1>"));
    assert!(html.contains("<p>Hello <strong>world</strong> and <code>x &lt; y</code>!</p>"));
    assert!(html.contains("<ul>\n<li>one</li>\n<li>two</li>\n</ul>"));
}
