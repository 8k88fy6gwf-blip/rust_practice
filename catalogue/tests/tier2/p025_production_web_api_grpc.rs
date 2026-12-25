#[test]
fn matches_static_and_param_routes() {
    let mut r = Router::new();
    r.add(Method::Get, "/users/:id/posts/:post_id", "get_post");
    r.add(Method::Post, "/users", "create_user");

    let m = r.match_route(Method::Get, "/users/42/posts/9?full=1").unwrap();
    assert_eq!(m.handler_id, "get_post");
    assert_eq!(m.params.get("id").map(String::as_str), Some("42"));
    assert_eq!(m.params.get("post_id").map(String::as_str), Some("9"));
    assert!(r.match_route(Method::Delete, "/users/42/posts/9").is_none());
}

#[test]
fn matches_wildcard_tail() {
    let mut r = Router::new();
    r.add(Method::Get, "/assets/*filepath", "serve_asset");

    let m = r.match_route(Method::Get, "/assets/css/theme/dark.css").unwrap();
    assert_eq!(m.handler_id, "serve_asset");
    assert_eq!(m.params.get("filepath").map(String::as_str), Some("css/theme/dark.css"));
}

#[test]
fn dispatch_enforces_auth_and_propagates_trace_id() {
    let mut r = Router::new();
    r.add(Method::Get, "/health", "ok");

    let mut headers = HashMap::new();
    headers.insert("x-trace-id".into(), "trace-123".into());
    let req = Request { method: Method::Get, path: "/health".into(), headers: headers.clone() };
    let unauth = dispatch(&r, &req, Some("Bearer secret"));
    assert_eq!(unauth.status, 401);
    assert_eq!(unauth.trace_id.as_deref(), Some("trace-123"));

    headers.insert("authorization".into(), "Bearer secret".into());
    let req_ok = Request { method: Method::Get, path: "/health".into(), headers };
    let ok = dispatch(&r, &req_ok, Some("Bearer secret"));
    assert_eq!(ok.status, 200);
    assert_eq!(ok.body, "ok");
    assert_eq!(ok.trace_id.as_deref(), Some("trace-123"));
}
