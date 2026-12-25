#[test]
fn map_adjacent_and_reject_overlap() {
    let mut mem = GuestMemory::new();
    mem.map_region(0, 0x1000, 0x2000).unwrap();
    mem.map_region(1, 0x3000, 0x1000).unwrap();
    assert_eq!(mem.total_bytes(), 0x3000);
    assert_eq!(mem.map_region(2, 0x2800, 0x1000), Err(MemoryError::Overlap));
    assert_eq!(mem.map_region(3, 0x5000, 0), Err(MemoryError::ZeroSize));
    assert_eq!(mem.map_region(4, u64::MAX - 8, 16), Err(MemoryError::AddressOverflow));
}

#[test]
fn read_write_round_trip_and_slot_lookup() {
    let mut mem = GuestMemory::new();
    mem.map_region(10, 0x0010_0000, 4096).unwrap();
    assert_eq!(mem.find_slot(0x0010_0100, 4), Some(10));
    assert_eq!(mem.find_slot(0x0010_0ffe, 4), None);

    mem.write(0x0010_0020, b"vmlinux").unwrap();
    let mut out = [0u8; 7];
    mem.read(0x0010_0020, &mut out).unwrap();
    assert_eq!(&out, b"vmlinux");
}

#[test]
fn reject_cross_region_or_unmapped_access() {
    let mut mem = GuestMemory::new();
    mem.map_region(0, 0x1000, 16).unwrap();
    mem.map_region(1, 0x1010, 16).unwrap();
    let mut buf = [0u8; 4];
    assert_eq!(
        mem.read(0x100e, &mut buf),
        Err(MemoryError::Unmapped { gpa: 0x100e, len: 4 })
    );
    assert_eq!(
        mem.write(0x2000, &[1, 2]),
        Err(MemoryError::Unmapped { gpa: 0x2000, len: 2 })
    );
}
