#[test]
fn gf256_mul_and_inv_identities() {
    assert_eq!(gf_add(0x57, 0x83), 0xd4);
    assert_eq!(gf_mul(0x80, 0x02), 0x1d);
    assert_eq!(gf_mul(0x57, 0x83), 0x31);
    assert_eq!(gf_mul(0x57, 0x83), gf_mul(0x83, 0x57));
    assert_eq!(gf_inv(0), None);
    for a in 1u8..=255 {
        let inv = gf_inv(a).unwrap();
        assert_eq!(gf_mul(a, inv), 1);
    }
}

#[test]
fn recovers_single_missing_shard() {
    let data = vec![
        b"alpha123".to_vec(),
        b"bravo456".to_vec(),
        b"charlie!".to_vec(),
    ];
    let (p, q) = compute_parity(&data);
    let mut shards: Vec<Option<Vec<u8>>> = data.iter().cloned().map(Some).collect();
    shards[1] = None;
    recover_data_shards(&mut shards, &p, &q).unwrap();
    assert_eq!(shards[1].as_deref(), Some(b"bravo456".as_slice()));
}

#[test]
fn recovers_two_missing_shards_and_rejects_three() {
    let data = vec![
        b"shard-00".to_vec(),
        b"shard-01".to_vec(),
        b"shard-02".to_vec(),
        b"shard-03".to_vec(),
    ];
    let (p, q) = compute_parity(&data);
    let mut shards: Vec<Option<Vec<u8>>> = data.iter().cloned().map(Some).collect();
    shards[0] = None;
    shards[3] = None;
    recover_data_shards(&mut shards, &p, &q).unwrap();
    assert_eq!(shards[0].as_deref(), Some(b"shard-00".as_slice()));
    assert_eq!(shards[3].as_deref(), Some(b"shard-03".as_slice()));

    shards[0] = None;
    shards[1] = None;
    shards[2] = None;
    assert!(recover_data_shards(&mut shards, &p, &q).is_err());
}
