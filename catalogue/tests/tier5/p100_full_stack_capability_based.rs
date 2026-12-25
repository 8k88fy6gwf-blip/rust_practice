#[test]
fn allocate_validate_and_revoke_invalidates_stale_token() {
    let mut caps = CapTable::new();
    let tok = caps.allocate(42, Rights::READ.union(Rights::WRITE));
    assert_eq!(caps.validate(tok, Rights::READ), Ok(42));
    assert_eq!(caps.validate(tok, Rights::EXEC), Err(CapError::InsufficientRights));

    caps.revoke(tok).unwrap();
    let reused = caps.allocate(99, Rights::READ);
    assert_eq!(reused.slot, tok.slot);
    assert_ne!(reused.generation, tok.generation);
    assert_eq!(caps.validate(tok, Rights::READ), Err(CapError::InvalidToken));
    assert_eq!(caps.validate(reused, Rights::READ), Ok(99));
}

#[test]
fn derive_attenuates_and_forbids_escalation() {
    let mut caps = CapTable::new();
    let root = caps.allocate(7, Rights::READ.union(Rights::GRANT));
    let ro = caps.derive(root, Rights::READ).unwrap();
    assert_eq!(caps.validate(ro, Rights::READ), Ok(7));
    assert_eq!(caps.derive(ro, Rights::READ), Err(CapError::InsufficientRights));
    assert_eq!(
        caps.derive(root, Rights::READ.union(Rights::WRITE)),
        Err(CapError::CannotEscalate)
    );
}

#[test]
fn forged_slot_or_double_revoke_fails() {
    let mut caps = CapTable::new();
    let forged = CapToken { slot: 99, generation: 1 };
    assert_eq!(caps.validate(forged, Rights::READ), Err(CapError::InvalidToken));
    assert_eq!(caps.revoke(forged), Err(CapError::InvalidToken));
}
