#[test]
fn sha1_matches_known_vectors() {
    assert_eq!(
        hex_encode(&sha1(b"")),
        "da39a3ee5e6b4b0d3255bfef95601890afd80709"
    );
    assert_eq!(
        hex_encode(&sha1(b"abc")),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(
        hex_encode(&sha1(b"hello")),
        "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
    );
}

#[test]
fn hash_object_matches_real_git_blob_id() {
    // `printf 'hello\n' | git hash-object --stdin`
    assert_eq!(
        hash_object(ObjectKind::Blob, b"hello\n"),
        "ce013625030ba8dba906f756967f9e9ca394464a"
    );
    // Empty blob object ID in Git
    assert_eq!(
        hash_object(ObjectKind::Blob, b""),
        "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
    );
}

#[test]
fn format_and_parse_round_trip() {
    let payload = b"tree 012345\n";
    let raw = format_object(ObjectKind::Commit, payload);
    assert!(raw.starts_with(b"commit 12\0"));
    let (kind, body) = parse_object(&raw).unwrap();
    assert_eq!(kind, ObjectKind::Commit);
    assert_eq!(body, payload);
}

#[test]
fn parse_rejects_corrupt_header_or_length() {
    assert!(parse_object(b"blob 5").is_err());
    assert!(parse_object(b"tag 2\0hi").is_err());
    assert!(parse_object(b"blob 9\0hi").is_err());
}
