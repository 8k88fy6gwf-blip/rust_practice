#[test]
fn merkle_root_changes_on_any_input_mutation() {
    let a = [b"main.rs".as_slice(), b"lib.rs", b"Cargo.toml"];
    let b = [b"main.rs".as_slice(), b"lib.rs!", b"Cargo.toml"];
    assert_eq!(merkle_root(&a), merkle_root(&a));
    assert_ne!(merkle_root(&a), merkle_root(&b));
    assert_eq!(merkle_root(&[]), hash_leaf(&[]));
}

#[test]
fn inclusion_proof_verifies_every_leaf() {
    let leaves = [b"f0".as_slice(), b"f1", b"f2", b"f3", b"f4"];
    let root = merkle_root(&leaves);
    for (i, leaf) in leaves.iter().enumerate() {
        let proof = merkle_proof(&leaves, i).unwrap();
        assert!(verify_proof(leaf, &proof, root));
        assert!(!verify_proof(b"tampered", &proof, root));
    }
    assert!(merkle_proof(&leaves, 5).is_none());
}

#[test]
fn domain_separation_distinguishes_leaf_and_node() {
    let x = hash_leaf(b"abc");
    let combined = [x.to_be_bytes(), x.to_be_bytes()].concat();
    assert_ne!(hash_node(x, x), hash_leaf(&combined));
}
