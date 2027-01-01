#[test]
fn snapshot_reads_and_read_your_writes() {
    let mut db = SerializableMvcc::new();
    let t0 = db.begin();
    assert!(db.write(t0, "x", 10));
    assert_eq!(db.read(t0, "x"), Some(10));
    let c0 = db.commit(t0).unwrap();
    assert_eq!(c0, 1);
    assert_eq!(db.latest("x"), Some(10));
    let tx = db.begin();
    db.write(tx, "x", 99);
    assert_eq!(db.read(tx, "x"), Some(99), "read-your-writes");
    assert_eq!(db.latest("x"), Some(10), "uncommitted invisible");
    db.commit(tx).unwrap();
    assert_eq!(db.latest("x"), Some(99));
}

#[test]
fn serializability_aborts_stale_reads_and_write_conflicts() {
    let mut db = SerializableMvcc::new();
    let setup = db.begin();
    db.write(setup, "a", 1);
    db.commit(setup).unwrap();
    let t1 = db.begin();
    let t2 = db.begin();
    assert_eq!(db.read(t1, "a"), Some(1));
    db.write(t2, "a", 2);
    db.commit(t2).unwrap();
    assert!(db.read(t1, "a").is_some());
    assert_eq!(db.commit(t1), Err(()), "stale read must abort");

    let w1 = db.begin();
    let w2 = db.begin();
    db.write(w1, "b", 1);
    db.write(w2, "b", 2);
    db.commit(w1).unwrap();
    assert_eq!(db.commit(w2), Err(()), "write-write conflict must abort");
    assert_eq!(db.latest("b"), Some(1));
}

#[test]
fn abort_and_latest_versions() {
    let mut db = SerializableMvcc::new();
    let t = db.begin();
    db.write(t, "k", 5);
    assert!(db.abort(t));
    assert!(!db.abort(t));
    assert_eq!(db.latest("k"), None);
    assert!(db.commit(999).is_err());
    let a = db.begin();
    let b = db.begin();
    db.write(a, "m", 1);
    db.write(b, "n", 2);
    assert!(db.commit(a).is_ok());
    assert!(db.commit(b).is_ok(), "disjoint writes may commit");
    assert_eq!(db.latest_ts("m"), Some(1));
    assert_eq!(db.latest_ts("n"), Some(2));
}
