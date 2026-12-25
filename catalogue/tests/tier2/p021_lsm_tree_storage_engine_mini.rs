#[test]
fn wal_roundtrip_and_crc() {
    let records = vec![
        Record::Put(b"alpha".to_vec(), b"1".to_vec()),
        Record::Put(b"beta".to_vec(), b"22".to_vec()),
        Record::Delete(b"alpha".to_vec()),
    ];
    let mut buf = Vec::new();
    for r in &records {
        buf.extend_from_slice(&encode_record(r));
    }
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(decode_records(&buf).unwrap(), records);
}

#[test]
fn wal_detects_corruption_and_truncation() {
    let mut buf = encode_record(&Record::Put(b"k".to_vec(), b"val".to_vec()));
    let truncated = buf[..buf.len() - 2].to_vec();
    assert_eq!(decode_records(&truncated), Err(WalError::Truncated));

    buf[10] ^= 0xFF;
    assert!(matches!(
        decode_records(&buf),
        Err(WalError::ChecksumMismatch { .. })
    ));
}

#[test]
fn memtable_replay_and_tombstone() {
    let mut wal = Vec::new();
    wal.extend_from_slice(&encode_record(&Record::Put(b"a".to_vec(), b"1".to_vec())));
    wal.extend_from_slice(&encode_record(&Record::Put(b"b".to_vec(), b"2".to_vec())));
    wal.extend_from_slice(&encode_record(&Record::Delete(b"a".to_vec())));

    let mut mt = MemTable::new();
    assert_eq!(mt.replay_wal(&wal).unwrap(), 3);
    assert_eq!(mt.len(), 2);
    assert_eq!(mt.get(b"a"), Some(None));
    assert_eq!(mt.get(b"b"), Some(Some(b"2".as_slice())));
    assert_eq!(mt.get(b"c"), None);

    let flushed = mt.flush_entries();
    assert!(mt.is_empty());
    assert_eq!(flushed[0].0, b"a");
    assert_eq!(flushed[0].1, None);
}

#[test]
fn merge_sstables_newest_wins_and_drops_tombstones() {
    let s0 = vec![
        (b"a".to_vec(), Some(b"old".to_vec())),
        (b"b".to_vec(), Some(b"keep".to_vec())),
        (b"c".to_vec(), Some(b"gone".to_vec())),
    ];
    let s1 = vec![
        (b"a".to_vec(), Some(b"new".to_vec())),
        (b"c".to_vec(), None),
        (b"d".to_vec(), Some(b"added".to_vec())),
    ];
    let out = merge_sstables(&[s0, s1]);
    assert_eq!(
        out,
        vec![
            (b"a".to_vec(), b"new".to_vec()),
            (b"b".to_vec(), b"keep".to_vec()),
            (b"d".to_vec(), b"added".to_vec()),
        ]
    );
}
