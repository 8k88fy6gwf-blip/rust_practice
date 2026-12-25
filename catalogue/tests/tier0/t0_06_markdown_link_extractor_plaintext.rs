#[test]
fn extracts_links_and_skips_images() {
    let md = "See [Rust](https://www.rust-lang.org) and ![logo](logo.png) and [docs]( ./docs/index.md ).";
    let links = extract_links(md);
    assert_eq!(
        links,
        vec![
            Link {
                label: "Rust",
                url: "https://www.rust-lang.org"
            },
            Link {
                label: "docs",
                url: "./docs/index.md"
            },
        ]
    );
}

#[test]
fn handles_unclosed_brackets_safely() {
    let md = "broken [link without close and [ok](https://example.com)";
    assert_eq!(extract_links(md), vec![Link { label: "ok", url: "https://example.com" }]);
}

#[test]
fn extracts_atx_headings() {
    let md = "# Title\n## Section\n#notheading\n####### too deep\n";
    let headings = extract_headings(md);
    assert_eq!(
        headings,
        vec![
            Heading { level: 1, text: "Title" },
            Heading { level: 2, text: "Section" },
        ]
    );
}

#[test]
fn strips_markdown_to_plaintext() {
    let md = "# Hello **World**\nRead [the book](https://doc.rust-lang.org) with `cargo`.";
    assert_eq!(
        strip_to_plaintext(md),
        "Hello World\nRead the book with cargo."
    );
}
