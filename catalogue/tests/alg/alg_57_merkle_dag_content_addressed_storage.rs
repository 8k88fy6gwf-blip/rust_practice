#[test]
fn sha256_matches_known_vectors() {
    let hex = |d: [u8; 32]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(hex(sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hex(sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn dag_round_trip_dedup_and_tamper_detection() {
    let mut store = MerkleStore::new();
    let data = b"abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz".to_vec();
    let root = store.build_dag(&data, 16);
    assert_eq!(store.verify_and_read(&root), Some(data.clone()));
    let before = store.nodes.len();
    let root2 = store.build_dag(&data, 16);
    assert_eq!(root, root2);
    assert_eq!(store.nodes.len(), before);
    assert!(store.tamper(&root));
    assert!(store.verify_and_read(&root).is_none());
}

#[test]
fn empty_and_single_chunk_cases() {
    let mut store = MerkleStore::new();
    let empty_root = store.build_dag(&[], 8);
    assert_eq!(store.verify_and_read(&empty_root), Some(Vec::new()));
    let root = store.build_dag(b"hello", 8);
    assert_eq!(store.get(&root).unwrap().children.len(), 0);
    assert_eq!(store.verify_and_read(&root), Some(b"hello".to_vec()));
}
