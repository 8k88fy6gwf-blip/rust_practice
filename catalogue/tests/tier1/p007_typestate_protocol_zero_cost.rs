#[test]
fn builds_request_in_either_state_order() {
    let req1 = RequestBuilder::new()
        .method("GET")
        .url("https://example.com/a")
        .header("Accept", "application/json")
        .build();
    assert_eq!(req1.method, "GET");
    assert_eq!(req1.url, "https://example.com/a");
    assert_eq!(req1.headers, vec![("Accept".into(), "application/json".into())]);
    assert_eq!(req1.body, None);

    let req2 = RequestBuilder::default()
        .header("Content-Type", "text/plain")
        .url("https://example.com/b")
        .body("payload")
        .method("POST")
        .build();
    assert_eq!(req2.method, "POST");
    assert_eq!(req2.url, "https://example.com/b");
    assert_eq!(req2.body.as_deref(), Some("payload"));
}

#[test]
fn marker_types_are_zero_sized() {
    assert_eq!(std::mem::size_of::<NoMethod>(), 0);
    assert_eq!(std::mem::size_of::<HasMethod>(), 0);
    assert_eq!(std::mem::size_of::<NoUrl>(), 0);
    assert_eq!(std::mem::size_of::<HasUrl>(), 0);
    assert_eq!(
        std::mem::size_of::<RequestBuilder<NoMethod, NoUrl>>(),
        std::mem::size_of::<RequestBuilder<HasMethod, HasUrl>>()
    );
}

#[test]
fn allows_overriding_method_and_url() {
    let req = RequestBuilder::new()
        .method("GET")
        .method("DELETE")
        .url("https://a.invalid")
        .url("https://b.invalid")
        .build();
    assert_eq!(req.method, "DELETE");
    assert_eq!(req.url, "https://b.invalid");
}
