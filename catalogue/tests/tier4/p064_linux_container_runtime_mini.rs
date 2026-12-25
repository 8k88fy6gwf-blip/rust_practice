#[test]
fn parse_and_format_memory_max() {
    assert_eq!(parse_memory_max("max\n"), Ok(MemoryLimit::Max));
    assert_eq!(parse_memory_max("134217728"), Ok(MemoryLimit::Bytes(134_217_728)));
    assert_eq!(format_memory_max(MemoryLimit::Max), "max");
    assert_eq!(format_memory_max(MemoryLimit::Bytes(4096)), "4096");
    assert!(parse_memory_max("").is_err());
    assert!(parse_memory_max("-1").is_err());
    assert!(parse_memory_max("128M").is_err());
}

#[test]
fn parse_memory_events_table() {
    let raw = "low 0\nhigh 12\nmax 3\noom 1\noom_kill 1\n";
    let events = parse_memory_events(raw).unwrap();
    assert_eq!(events.get("high"), Some(&12));
    assert_eq!(events.get("oom_kill"), Some(&1));
    assert_eq!(events.len(), 5);
    assert!(parse_memory_events("oom notanumber").is_err());
}

#[test]
fn namespace_clone_flags_combine() {
    let cfg = ContainerConfig {
        hostname: "box-1".into(),
        rootfs: "/var/lib/rootfs".into(),
        memory_limit: MemoryLimit::Bytes(64 * 1024 * 1024),
        namespaces: vec![Namespace::Pid, Namespace::Mount, Namespace::Pid, Namespace::Net],
    };
    let flags = cfg.clone_flags();
    assert_eq!(flags, 0x2000_0000 | 0x0002_0000 | 0x4000_0000);
    assert!(cfg.validate().is_ok());
}

#[test]
fn config_validation_rejects_bad_inputs() {
    let bad_root = ContainerConfig {
        hostname: "ok".into(),
        rootfs: "relative/../path".into(),
        memory_limit: MemoryLimit::Max,
        namespaces: vec![],
    };
    assert!(bad_root.validate().is_err());

    let zero_mem = ContainerConfig {
        hostname: "ok".into(),
        rootfs: "/srv/box".into(),
        memory_limit: MemoryLimit::Bytes(0),
        namespaces: vec![],
    };
    assert!(zero_mem.validate().is_err());

    let bad_host = ContainerConfig {
        hostname: "bad host!".into(),
        rootfs: "/srv/box".into(),
        memory_limit: MemoryLimit::Max,
        namespaces: vec![],
    };
    assert!(bad_host.validate().is_err());
}
