#[test]
fn trait_object_matchers_filter_contacts() {
    let mut book = ContactBook::new();
    book.add(Contact {
        name: "bob".into(),
        email: "bob@rust.org".into(),
        tags: vec!["Rust".into(), "work".into()],
    });
    book.add(Contact {
        name: "Alice".into(),
        email: "alice@example.com".into(),
        tags: vec!["friend".into()],
    });

    let by_tag = book.search_with(&TagMatcher { tag: "rust".into() });
    assert_eq!(by_tag.len(), 1);
    assert_eq!(by_tag[0].name, "bob");

    let by_domain = book.search_with(&DomainMatcher {
        domain: "EXAMPLE.COM".into(),
    });
    assert_eq!(by_domain.len(), 1);
    assert_eq!(by_domain[0].name, "Alice");
}

#[test]
fn closure_filter_and_case_insensitive_sort() {
    let mut book = ContactBook::new();
    book.add(Contact {
        name: "charlie".into(),
        email: "c@x.io".into(),
        tags: vec![],
    });
    book.add(Contact {
        name: "Alice".into(),
        email: "a@x.io".into(),
        tags: vec!["vip".into()],
    });
    book.add(Contact {
        name: "bob".into(),
        email: "b@x.io".into(),
        tags: vec![],
    });

    let names: Vec<&str> = book.sorted_by_name().into_iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["Alice", "bob", "charlie"]);

    let vips = book.filter(|c| !c.tags.is_empty());
    assert_eq!(vips.len(), 1);
    assert_eq!(vips[0].name, "Alice");
}

#[test]
fn empty_book_defaults() {
    let book = ContactBook::new();
    assert!(book.is_empty());
    assert_eq!(book.len(), 0);
    assert!(book.sorted_by_name().is_empty());
}
