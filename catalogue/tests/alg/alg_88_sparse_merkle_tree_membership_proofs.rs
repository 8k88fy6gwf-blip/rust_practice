#[test]
fn update_proof_inclusion_and_root_transitions() {
    let mut tree = SparseMerkleTree::new(16);
    let empty_root = tree.root();
    tree.update(42, b"alpha".to_vec());
    let root1 = tree.root();
    assert_ne!(root1, empty_root);
    let proof = tree.prove(42);
    assert_eq!(proof.value.as_deref(), Some(b"alpha".as_slice()));
    assert!(verify_proof(&root1, &proof));
    tree.update(42, b"beta".to_vec());
    let root2 = tree.root();
    assert_ne!(root2, root1);
    let proof2 = tree.prove(42);
    assert!(verify_proof(&root2, &proof2));
    assert!(!verify_proof(&root1, &proof2));
    assert_eq!(tree.get(42).map(|v| v.as_slice()), Some(b"beta".as_slice()));
}

#[test]
fn non_inclusion_proofs_and_multiple_leaves() {
    let mut tree = SparseMerkleTree::new(12);
    for i in 0..20u32 { tree.update(i * 13 + 1, format!("v{i}").into_bytes()); }
    let root = tree.root();
    for i in 0..20u32 {
        let p = tree.prove(i * 13 + 1);
        assert!(verify_proof(&root, &p));
    }
    let absent = 7u32;
    assert!(tree.get(absent).is_none());
    let proof = tree.prove(absent);
    assert!(proof.value.is_none());
    assert!(verify_proof(&root, &proof));
    // Injecting a fake value breaks non-inclusion proof.
    let mut fake = proof.clone();
    fake.value = Some(b"fabricated".to_vec());
    assert!(!verify_proof(&root, &fake));
}

#[test]
fn tampered_proofs_and_deletions_are_rejected() {
    let mut tree = SparseMerkleTree::new(16);
    tree.update(1000, b"payload".to_vec());
    let root = tree.root();
    let mut proof = tree.prove(1000);
    assert!(verify_proof(&root, &proof));
    proof.siblings[3][0] ^= 0x01;
    assert!(!verify_proof(&root, &proof));
    let mut proof2 = tree.prove(1000);
    proof2.value = Some(b"other".to_vec());
    assert!(!verify_proof(&root, &proof2));
    tree.delete(1000);
    let root_after = tree.root();
    assert_ne!(root_after, root);
    assert!(tree.get(1000).is_none());
    assert!(verify_proof(&root_after, &tree.prove(1000)));
}
