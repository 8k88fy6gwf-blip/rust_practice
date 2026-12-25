#[test]
fn parses_http_request_zero_copy() {
    let raw = "POST /users?a=1 HTTP/1.1\r\nHost: example.com\r\nContent-Length: 5\r\n\r\nhello";
    let req = parse_http_request(raw).unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/users?a=1");
    assert_eq!(req.version, "HTTP/1.1");
    assert_eq!(req.headers, vec![("Host", "example.com"), ("Content-Length", "5")]);
    assert_eq!(req.body, "hello");
}

#[test]
fn rejects_malformed_http_request() {
    assert!(parse_http_request("").is_err());
    assert!(parse_http_request("GET /only_two\r\n\r\n").is_err());
    assert!(parse_http_request("GET / HTTP/1.1\r\nBadHeader\r\n\r\n").is_err());
}

#[test]
fn router_prefers_static_over_param_and_captures_wildcard() {
    let mut r = Router::new();
    r.insert("/", "home");
    r.insert("/users/me", "profile");
    r.insert("/users/:id/posts/:post", "post_detail");
    r.insert("/files/*rest", "static_file");

    assert_eq!(r.route("/").map(|(h, _)| *h), Some("home"));
    assert_eq!(r.route("/users/me").map(|(h, _)| *h), Some("profile"));

    let (h, params) = r.route("/users/42/posts/7?full=1").unwrap();
    assert_eq!(*h, "post_detail");
    assert_eq!(params["id"], "42");
    assert_eq!(params["post"], "7");

    let (h, params) = r.route("/files/css/app.css").unwrap();
    assert_eq!(*h, "static_file");
    assert_eq!(params["rest"], "css/app.css");
}

#[test]
fn router_returns_none_for_unknown_path() {
    let mut r = Router::new();
    r.insert("/users/:id", "user");
    assert!(r.route("/posts/1").is_none());
    assert!(r.route("/users/1/extra").is_none());
}
