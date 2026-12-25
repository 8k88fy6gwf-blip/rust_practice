#[test]
fn snapshot_isolation_hides_concurrent_commits() {
    let mut store = MvccStore::new();
    let t0 = store.begin();
    store.put(t0, "a", "1").unwrap();
    store.commit(t0).unwrap();

    let reader = store.begin();
    let writer = store.begin();
    store.put(writer, "a", "2").unwrap();
    store.commit(writer).unwrap();

    assert_eq!(store.get(reader, "a").unwrap().as_deref(), Some("1"));
    let fresh = store.begin();
    assert_eq!(store.get(fresh, "a").unwrap().as_deref(), Some("2"));
}

#[test]
fn first_committer_wins_on_write_conflict() {
    let mut store = MvccStore::new();
    let t1 = store.begin();
    let t2 = store.begin();
    store.put(t1, "x", "10").unwrap();
    store.put(t2, "x", "20").unwrap();

    assert!(store.commit(t1).is_ok());
    assert_eq!(
        store.commit(t2),
        Err(TxError::WriteConflict {
            key: "x".to_string()
        })
    );
}

#[test]
fn read_your_own_writes_delete_and_abort() {
    let mut store = MvccStore::new();
    let t1 = store.begin();
    store.put(t1, "k", "v").unwrap();
    assert_eq!(store.get(t1, "k").unwrap().as_deref(), Some("v"));
    store.commit(t1).unwrap();

    let t2 = store.begin();
    store.delete(t2, "k").unwrap();
    assert_eq!(store.get(t2, "k").unwrap(), None);
    store.abort(t2);

    let t3 = store.begin();
    assert_eq!(store.get(t3, "k").unwrap().as_deref(), Some("v"));
}
