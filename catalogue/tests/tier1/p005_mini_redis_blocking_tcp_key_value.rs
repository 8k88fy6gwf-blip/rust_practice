#[test]
fn set_get_del_basic() {
    let mut store = KvStore::new();
    assert_eq!(store.execute("PING", 0), "PONG");
    assert_eq!(store.execute("SET a hello", 0), "OK");
    assert_eq!(store.execute("GET a", 10), "hello");
    assert_eq!(store.execute("DEL a", 10), "1");
    assert_eq!(store.execute("DEL a", 10), "0");
    assert_eq!(store.execute("GET a", 10), "(nil)");
}

#[test]
fn ttl_expiration_is_enforced() {
    let mut store = KvStore::new();
    assert_eq!(store.execute("SET k v EX 5", 1000), "OK");
    assert_eq!(store.get("k", 5999), Some("v".to_string()));
    assert_eq!(store.get("k", 6000), None);
    assert_eq!(store.len_live(6000), 0);
}

#[test]
fn overwriting_clears_previous_ttl() {
    let mut store = KvStore::new();
    store.set("k".into(), "temp".into(), Some(100), 0);
    store.set("k".into(), "perm".into(), None, 50);
    assert_eq!(store.get("k", 10_000), Some("perm".to_string()));
}

#[test]
fn malformed_commands_return_err() {
    let mut store = KvStore::new();
    assert!(store.execute("", 0).starts_with("ERR"));
    assert!(store.execute("GET", 0).starts_with("ERR"));
    assert!(store.execute("SET a b EX nope", 0).starts_with("ERR"));
    assert!(store.execute("NOPE x", 0).starts_with("ERR"));
}
