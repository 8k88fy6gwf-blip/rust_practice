#[test]
fn canonical_address_check() {
    assert!(is_canonical(0x0000_7fff_ffff_f000));
    assert!(is_canonical(0xffff_8000_0000_0000));
    assert!(is_canonical(0xffff_ffff_ffff_ffff));
    assert!(!is_canonical(0x0001_0000_0000_0000));
    assert!(!is_canonical(0xffff_7fff_ffff_ffff));
}

#[test]
fn split_and_join_userspace_and_kernel_addresses() {
    let user = 0x0000_0000_0040_1234;
    let idx = split_vaddr(user).unwrap();
    assert_eq!(idx.pml4, 0);
    assert_eq!(idx.pdpt, 0);
    assert_eq!(idx.pd, 2);
    assert_eq!(idx.pt, 1);
    assert_eq!(idx.offset, 0x234);
    assert_eq!(join_vaddr(idx), user);

    let kern = 0xffff_ff80_0020_5abc;
    let kidx = split_vaddr(kern).unwrap();
    assert_eq!(kidx.pml4, 511);
    assert_eq!(kidx.offset, 0xabc);
    assert_eq!(join_vaddr(kidx), kern);

    assert!(split_vaddr(0x0000_8000_0000_0000).is_none());
}

#[test]
fn round_robin_preempts_on_quantum() {
    let mut sched = Scheduler::new(2);
    sched.spawn(1, 5);
    sched.spawn(2, 3);

    let trace: Vec<Option<u32>> = (0..9).map(|_| sched.tick()).collect();
    assert_eq!(
        trace,
        vec![
            Some(1),
            Some(1),
            Some(2),
            Some(2),
            Some(1),
            Some(1),
            Some(2),
            Some(1),
            None
        ]
    );
    assert_eq!(sched.live_tasks(), 0);
    assert_eq!(sched.current_pid(), None);
}
