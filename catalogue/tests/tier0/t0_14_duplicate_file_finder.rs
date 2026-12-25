#[test]
fn finds_duplicates_and_separates_same_size_distinct_files() {
    let base = std::env::temp_dir().join(format!("cat_t0_14_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("sub")).unwrap();

    std::fs::write(base.join("a.txt"), b"abcdef").unwrap();
    std::fs::write(base.join("sub/b.txt"), b"abcdef").unwrap();
    std::fs::write(base.join("c.txt"), b"abcxyz").unwrap(); // same len, different bytes
    std::fs::write(base.join("unique.txt"), b"hi").unwrap();

    let groups = find_duplicates(&base).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].len(), 2);
    assert_eq!(groups[0][0], base.join("a.txt"));
    assert_eq!(groups[0][1], base.join("sub/b.txt"));

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn files_equal_handles_empty_and_differing_files() {
    let base = std::env::temp_dir().join(format!("cat_t0_14_eq_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let e1 = base.join("e1");
    let e2 = base.join("e2");
    let d1 = base.join("d1");
    std::fs::write(&e1, b"").unwrap();
    std::fs::write(&e2, b"").unwrap();
    std::fs::write(&d1, b"x").unwrap();

    assert!(files_equal(&e1, &e2).unwrap());
    assert!(!files_equal(&e1, &d1).unwrap());

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn returns_empty_when_no_duplicates() {
    let base = std::env::temp_dir().join(format!("cat_t0_14_none_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("one.txt"), b"1").unwrap();
    std::fs::write(base.join("two.txt"), b"22").unwrap();

    assert!(find_duplicates(&base).unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&base);
}
