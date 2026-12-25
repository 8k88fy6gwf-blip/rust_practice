#[test]
fn formats_human_readable_sizes() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(2048), "2.0 KiB");
    assert_eq!(format_bytes(1024 * 1024 * 3), "3.0 MiB");
}

#[test]
fn scans_nested_directory_and_respects_max_depth() {
    let base = std::env::temp_dir().join(format!("cat_t0_10_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("sub")).unwrap();
    std::fs::write(base.join("a.txt"), b"hello").unwrap();
    std::fs::write(base.join("sub/b.txt"), b"world!").unwrap();

    let full = scan_tree(&base, None).unwrap();
    assert_eq!(full.dirs, 1);
    assert_eq!(full.files, 2);
    assert_eq!(full.total_bytes, 11);
    assert!(full.lines.iter().any(|l| l.contains("a.txt (5 B)")));
    assert!(full.lines.iter().any(|l| l.contains("b.txt (6 B)")));

    let shallow = scan_tree(&base, Some(1)).unwrap();
    assert_eq!(shallow.dirs, 1);
    assert_eq!(shallow.files, 1);
    assert_eq!(shallow.total_bytes, 5);

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn handles_empty_directory() {
    let base = std::env::temp_dir().join(format!("cat_t0_10_empty_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let res = scan_tree(&base, None).unwrap();
    assert_eq!(res.dirs, 0);
    assert_eq!(res.files, 0);
    assert_eq!(res.total_bytes, 0);
    assert_eq!(res.lines.len(), 1);

    let _ = std::fs::remove_dir_all(&base);
}
