#[test]
fn persists_and_replays_set_and_del() {
    let path = std::env::temp_dir().join(format!("cat_t0_17_replay_{}.log", std::process::id()));
    let _ = std::fs::remove_file(&path);

    {
        let mut kv = KvLog::open(&path).unwrap();
        kv.set("lang", "rust").unwrap();
        kv.set("lang", "rust-2021").unwrap();
        kv.set("temp", "value").unwrap();
        kv.remove("temp").unwrap();
        assert_eq!(kv.len(), 1);
    }

    let reopened = KvLog::open(&path).unwrap();
    assert_eq!(reopened.get("lang"), Some("rust-2021"));
    assert_eq!(reopened.get("temp"), None);
    assert_eq!(reopened.len(), 1);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn preserves_tabs_and_newlines_in_values() {
    let path = std::env::temp_dir().join(format!("cat_t0_17_esc_{}.log", std::process::id()));
    let _ = std::fs::remove_file(&path);

    {
        let mut kv = KvLog::open(&path).unwrap();
        kv.set("k\t1", "line1\nline2\\end").unwrap();
    }
    let reopened = KvLog::open(&path).unwrap();
    assert_eq!(reopened.get("k\t1"), Some("line1\nline2\\end"));

    let _ = std::fs::remove_file(&path);
}

#[test]
fn compact_shrinks_log_while_preserving_live_state() {
    let path = std::env::temp_dir().join(format!("cat_t0_17_cmp_{}.log", std::process::id()));
    let _ = std::fs::remove_file(&path);

    let mut kv = KvLog::open(&path).unwrap();
    for i in 0..20 {
        kv.set("counter", &i.to_string()).unwrap();
    }
    kv.set("keep", "yes").unwrap();
    let before = std::fs::metadata(&path).unwrap().len();

    kv.compact().unwrap();
    let after = std::fs::metadata(&path).unwrap().len();
    assert!(after < before);

    let reopened = KvLog::open(&path).unwrap();
    assert_eq!(reopened.get("counter"), Some("19"));
    assert_eq!(reopened.get("keep"), Some("yes"));

    let _ = std::fs::remove_file(&path);
}
