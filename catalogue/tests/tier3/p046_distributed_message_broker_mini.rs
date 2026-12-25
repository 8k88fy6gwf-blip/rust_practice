#[test]
fn append_and_read_roundtrip_across_segments() {
    let mut log = CommitLog::new(64, 2);
    for i in 0..20 {
        let msg = format!("msg-{i:02}");
        assert_eq!(log.append(msg.as_bytes()), i);
    }
    assert_eq!(log.next_offset(), 20);
    assert!(log.segment_count() > 1);
    for i in 0..20 {
        let expected = format!("msg-{i:02}").into_bytes();
        assert_eq!(log.read(i), Some(expected));
    }
    assert_eq!(log.read(20), None);
}

#[test]
fn sparse_index_records_every_stride() {
    let mut log = CommitLog::new(1024, 4);
    for i in 0..10 {
        log.append(format!("ev-{i}").as_bytes());
    }
    let idx = log.segment_index(0).unwrap();
    let offsets: Vec<u64> = idx.iter().map(|e| e.offset).collect();
    assert_eq!(offsets, vec![0, 4, 8]);
    assert_eq!(log.read(7), Some(b"ev-7".to_vec()));
}

#[test]
fn empty_log_returns_none() {
    let log = CommitLog::new(128, 2);
    assert_eq!(log.next_offset(), 0);
    assert_eq!(log.read(0), None);
}
