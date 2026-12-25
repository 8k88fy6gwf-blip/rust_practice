#[test]
fn root_and_mkdir_resolve_path() {
    let mut fs = InodeFs::new();
    let root = fs.getattr(ROOT_INO).unwrap();
    assert_eq!(root.kind, NodeKind::Dir);
    assert_eq!(fs.resolve_path("/"), Ok(ROOT_INO));

    let etc = fs.mkdir(ROOT_INO, "etc", 0o755).unwrap();
    let conf = fs.create(etc, "app.conf", 0o644).unwrap();
    assert_eq!(fs.resolve_path("/etc"), Ok(etc));
    assert_eq!(fs.resolve_path("/etc/app.conf"), Ok(conf));

    let listing = fs.readdir(ROOT_INO).unwrap();
    assert_eq!(listing, vec![("etc".into(), etc, NodeKind::Dir)]);
}

#[test]
fn file_write_read_with_offset() {
    let mut fs = InodeFs::new();
    let f = fs.create(ROOT_INO, "data.bin", 0o644).unwrap();
    assert_eq!(fs.write(f, 0, b"hello world"), Ok(11));
    assert_eq!(fs.read(f, 6, 5), Ok(b"world".to_vec()));
    assert_eq!(fs.write(f, 13, b"!"), Ok(1));
    assert_eq!(fs.read(f, 10, 10), Ok(vec![b'd', 0, 0, b'!']));
    assert_eq!(fs.getattr(f).unwrap().size, 14);
}

#[test]
fn unlink_and_rmdir_enforce_posix_errors() {
    let mut fs = InodeFs::new();
    let d = fs.mkdir(ROOT_INO, "dir", 0o755).unwrap();
    fs.create(d, "a.txt", 0o644).unwrap();

    assert_eq!(fs.rmdir(ROOT_INO, "dir"), Err(FsError::NotEmpty));
    assert_eq!(fs.unlink(ROOT_INO, "dir"), Err(FsError::IsDir));
    fs.unlink(d, "a.txt").unwrap();
    assert_eq!(fs.lookup(d, "a.txt"), Err(FsError::NotFound));
    fs.rmdir(ROOT_INO, "dir").unwrap();
    assert_eq!(fs.lookup(ROOT_INO, "dir"), Err(FsError::NotFound));
}

#[test]
fn duplicate_and_not_dir_errors() {
    let mut fs = InodeFs::new();
    let f = fs.create(ROOT_INO, "file", 0o644).unwrap();
    assert_eq!(fs.create(ROOT_INO, "file", 0o644), Err(FsError::AlreadyExists));
    assert_eq!(fs.mkdir(f, "sub", 0o755), Err(FsError::NotDir));
    assert_eq!(fs.write(ROOT_INO, 0, b"x"), Err(FsError::IsDir));
}
