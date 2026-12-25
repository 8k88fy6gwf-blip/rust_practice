#[test]
fn token_bucket_refill_and_cap() {
    let mut bucket = TokenBucket::new(5.0, 2.0, 0.0);
    assert!(bucket.try_acquire(3.0, 0.0));
    assert!(bucket.try_acquire(2.0, 0.0));
    assert!(!bucket.try_acquire(1.0, 0.0));

    assert!((bucket.available(1.0) - 2.0).abs() < 1e-6);
    assert!(bucket.try_acquire(2.0, 1.0));
    assert!(!bucket.try_acquire(0.5, 1.0));
    assert!((bucket.available(100.0) - 5.0).abs() < 1e-6);
}

#[test]
fn router_longest_prefix_and_strip() {
    let mut router = ProxyRouter::new();
    router.add_route(
        "/",
        false,
        vec![Backend { id: "web".into(), addr: "10.0.0.1:80".into(), healthy: true }],
    );
    router.add_route(
        "/api/v1",
        true,
        vec![Backend { id: "api".into(), addr: "10.0.0.2:8080".into(), healthy: true }],
    );

    assert_eq!(
        router.select_backend("/api/v1/users"),
        Some(("10.0.0.2:8080".into(), "/users".into()))
    );
    assert_eq!(
        router.select_backend("/api/v1"),
        Some(("10.0.0.2:8080".into(), "/".into()))
    );
    assert_eq!(
        router.select_backend("/static/app.js"),
        Some(("10.0.0.1:80".into(), "/static/app.js".into()))
    );
}

#[test]
fn router_round_robin_skips_unhealthy() {
    let mut router = ProxyRouter::new();
    router.add_route(
        "/svc",
        false,
        vec![
            Backend { id: "b1".into(), addr: "b1".into(), healthy: true },
            Backend { id: "b2".into(), addr: "b2".into(), healthy: true },
            Backend { id: "b3".into(), addr: "b3".into(), healthy: true },
        ],
    );
    assert_eq!(router.select_backend("/svc/x").unwrap().0, "b1");
    assert_eq!(router.set_health("b2", false), 1);
    assert_eq!(router.select_backend("/svc/x").unwrap().0, "b3");
    assert_eq!(router.select_backend("/svc/x").unwrap().0, "b1");

    router.set_health("b1", false);
    router.set_health("b3", false);
    assert_eq!(router.select_backend("/svc/x"), None);
}
