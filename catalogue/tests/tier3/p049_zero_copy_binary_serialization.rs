#[test]
fn serialize_and_read_zero_copy_borrows_buffer() {
    let buf = serialize_record(42, "hello-rkyv");
    assert_eq!(buf.len() % 8, 0);
    let rec = read_record_zero_copy(&buf).unwrap();
    assert_eq!(rec.id, 42);
    assert_eq!(rec.label, "hello-rkyv");
    let buf_start = buf.as_ptr() as usize;
    let label_ptr = rec.label.as_ptr() as usize;
    assert!(label_ptr >= buf_start && label_ptr < buf_start + buf.len());
}

#[test]
fn rejects_misaligned_and_truncated_buffers() {
    let buf = serialize_record(1, "abc");
    assert_eq!(read_record_zero_copy(&buf[..buf.len() - 1]), Err(ArchiveError::Misaligned));
    assert_eq!(read_record_zero_copy(&[0_u8; 8]), Err(ArchiveError::Truncated));
}

#[test]
fn rejects_invalid_relative_offset_and_utf8() {
    let mut buf = serialize_record(7, "test");
    buf[8..12].copy_from_slice(&(-4_i32).to_le_bytes());
    assert_eq!(read_record_zero_copy(&buf), Err(ArchiveError::InvalidOffset));

    let mut bad_offset = serialize_record(7, "test");
    bad_offset[8..12].copy_from_slice(&999_i32.to_le_bytes());
    assert_eq!(read_record_zero_copy(&bad_offset), Err(ArchiveError::InvalidOffset));

    let mut bad_utf8 = serialize_record(7, "ab");
    bad_utf8[16] = 0xFF;
    assert_eq!(read_record_zero_copy(&bad_utf8), Err(ArchiveError::InvalidUtf8));
}
