#[test]
fn counts_single_file() {
    let path = std::env::temp_dir().join(format!("cat_t0_19_one_{}.txt", std::process::id()));
    let content = "hello world\nrust threads\n";
    std::fs::write(&path, content).unwrap();

    let c = count_file(&path).unwrap();
    assert_eq!(c.lines, 2);
    assert_eq!(c.words, 4);
    assert_eq!(c.bytes, content.len());

    let _ = std::fs::remove_file(&path);
}

#[test]
fn parallel_matches_single_threaded_total() {
    let base = std::env::temp_dir().join(format!("cat_t0_19_par_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let mut paths = Vec::new();
    for i in 0..6 {
        let p = base.join(format!("f{i}.txt"));
        std::fs::write(&p, format!("line {i} a b\nline {i} c\n")).unwrap();
        paths.push(p);
    }

    let single = count_files_parallel(&paths, 1).unwrap();
    let multi = count_files_parallel(&paths, 4).unwrap();
    assert_eq!(single, multi);
    assert_eq!(multi.lines, 12);
    assert_eq!(multi.words, 42);

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn empty_and_missing_file_behavior() {
    assert_eq!(count_files_parallel(&[], 4).unwrap(), FileCounts::default());
    let missing = std::env::temp_dir().join("cat_t0_19_does_not_exist_999.txt");
    assert!(count_files_parallel(&[missing], 2).is_err());
}
