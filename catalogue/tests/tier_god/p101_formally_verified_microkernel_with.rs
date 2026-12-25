#[test]
fn disjoint_and_readonly_shared_regions_pass_isolation() {
    let mut k = KernelModel::new(3);
    k.add_cap(0, Region { start: 0x1000, end: 0x2000 }, Rights::new(true, true, true));
    k.add_cap(1, Region { start: 0x2000, end: 0x3000 }, Rights::new(true, true, false));
    k.add_cap(1, Region { start: 0x4000, end: 0x5000 }, Rights::new(true, false, false));
    k.add_cap(2, Region { start: 0x4000, end: 0x5000 }, Rights::new(true, false, false));
    assert_eq!(k.verify_isolation(), Ok(()));
}

#[test]
fn cross_domain_writable_overlap_is_rejected() {
    let mut k = KernelModel::new(2);
    let a = k.add_cap(0, Region { start: 0x1000, end: 0x2000 }, Rights::new(true, true, false));
    let b = k.add_cap(1, Region { start: 0x1800, end: 0x2800 }, Rights::new(true, false, false));
    let errs = k.verify_isolation().unwrap_err();
    assert_eq!(errs, vec![Violation::WritableOverlap { a, b }]);
}

#[test]
fn derive_enforces_grant_and_attenuation() {
    let mut k = KernelModel::new(2);
    let root = k.add_cap(0, Region { start: 0x1000, end: 0x3000 }, Rights::new(true, false, true));
    assert_eq!(
        k.derive_cap(root, 1, Region { start: 0x1000, end: 0x2000 }, Rights::new(true, true, false)),
        Err(Violation::PrivilegeEscalation { parent: root })
    );
    assert_eq!(
        k.derive_cap(root, 1, Region { start: 0x0800, end: 0x2000 }, Rights::new(true, false, false)),
        Err(Violation::PrivilegeEscalation { parent: root })
    );
    let child = k
        .derive_cap(root, 1, Region { start: 0x1000, end: 0x2000 }, Rights::new(true, false, false))
        .unwrap();
    assert_eq!(
        k.derive_cap(child, 0, Region { start: 0x1000, end: 0x1800 }, Rights::new(true, false, false)),
        Err(Violation::MissingGrantRight { parent: child })
    );
    assert_eq!(k.verify_isolation(), Ok(()));
}

#[test]
fn invalid_domain_and_empty_region_are_reported() {
    let mut k = KernelModel::new(1);
    let c0 = k.add_cap(0, Region { start: 100, end: 100 }, Rights::new(true, false, false));
    let c1 = k.add_cap(5, Region { start: 200, end: 300 }, Rights::new(true, false, false));
    let errs = k.verify_isolation().unwrap_err();
    assert!(errs.contains(&Violation::EmptyOrInvertedRegion { cap: c0 }));
    assert!(errs.contains(&Violation::InvalidDomain { cap: c1, domain: 5 }));
}
